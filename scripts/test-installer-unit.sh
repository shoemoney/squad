#!/usr/bin/env bash
# Offline installer contracts. Only a tiny shell fixture is executed; no release
# binaries, providers, network, Docker or compilation are involved.
set -euo pipefail
ROOT=$(cd "${BASH_SOURCE[0]%/*}/.." && pwd)
python3 "$ROOT/scripts/test-installer-recovery.py"
exec python3 - "$ROOT" "$BASH" <<'PY'
import hashlib
import io
import os
import platform
from pathlib import Path
import shlex
import shutil
import subprocess
import signal
import time
import sys
import tarfile
import tempfile

ROOT = Path(sys.argv[1])
BASH = str(Path(sys.argv[2]).resolve())
MACOS = platform.system() == "Darwin"
TOOLS = ("uname", "mkdir", "mktemp", "rm", "cp", "mv", "chmod", "tar", "xz")
REAL = {name: shutil.which(name) for name in TOOLS}
# xz is deliberately unavailable on stock macOS. Keep its negative contract
# using a harmless placeholder; native libarchive must never invoke it.
if MACOS and not REAL["xz"]:
    REAL["xz"] = "/usr/bin/false"
HASH_TOOL = "sha256sum" if shutil.which("sha256sum") else "shasum"
HASH_PATH = shutil.which(HASH_TOOL)
HASH_COMMAND = shlex.quote(HASH_PATH or HASH_TOOL) + (" -a 256" if HASH_TOOL == "shasum" else "")
VERSION = "v99.88.77"
TARGET = "aarch64-apple-darwin" if MACOS else "x86_64-unknown-linux-gnu"
ARCHIVE = "squad-cli-" + TARGET + ".tar.xz"
PASS = 0
FAIL = 0
SKIP = 0


class NotRun(Exception):
    """A required fixture could not run; never count missing coverage as PASS."""


def required_tool(name):
    path = shutil.which(name)
    if not path:
        raise NotRun("required host tool missing from PATH: " + name)
    return path


def script(path, body):
    if path.is_symlink():
        path.unlink()
    path.write_text("#!" + BASH + "\nset -eu\n" + body)
    path.chmod(0o755)


class Case:
    def __init__(self, root):
        self.root = root
        self.bin = root / "bin"
        self.home = root / "home"
        self.mirror = root / "mirror"
        self.dest = root / "install"
        for directory in (self.bin, self.home, self.mirror):
            directory.mkdir()
        for name, path in REAL.items():
            if not path and name == "xz" and MACOS:
                continue
            if not path:
                raise NotRun("required host tool missing from PATH: " + name)
            (self.bin / name).symlink_to(path)
        (self.bin / "bash").symlink_to(BASH)
        # Every installer subprocess sees only this whitelist. In particular,
        # none of awk/sed/grep/head/tail/cut/tr/ls/basename/dirname/touch/cat exists.
        os_name, arch = ("Darwin", "arm64") if MACOS else ("Linux", "x86_64")
        script(self.bin / "uname", 'case "$1" in -s) echo ' + os_name +
               ';; -m) echo ' + arch + ';; *) exit 1;; esac\n')
        script(self.bin / "ldd", 'echo "ldd (GNU libc) 2.39"\n')
        script(self.bin / "curl", '''printf 'curl %s\\n' "$*" >> "$DOWNLOAD_LOG"
output=""; url=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    -o) output="$2"; shift;;
    -w) shift;;
    http*) url="$1";;
  esac
  shift
done
case "$url" in
  */releases/latest) printf '%s' 'https://github.com/shoemoney/squad/releases/tag/v99.88.77';;
  */releases/latest-json) exit 1;;
  *)
    if [ -n "$output" ]; then
      "''' + REAL["cp"] + '''" "$MIRROR/${url##*/}" "$output"
    else
      while IFS= read -r line || [ -n "$line" ]; do printf '%s\\n' "$line"; done < "$MIRROR/${url##*/}"
    fi;;
esac
''')
        script(self.bin / "wget", '''printf 'wget %s\\n' "$*" >> "$DOWNLOAD_LOG"
output=""; url=""; spider=0
while [ "$#" -gt 0 ]; do
  case "$1" in
    -O) output="$2"; shift;;
    -qO-) output="-";;
    --spider) spider=1;;
    http*) url="$1";;
  esac
  shift
done
if [ "$spider" = 1 ]; then
  printf '  Location: https://github.com/shoemoney/squad/releases/tag/v99.88.77\\r\\n' >&2
  exit 8
fi
if [ "$output" = - ]; then
  while IFS= read -r line || [ -n "$line" ]; do printf '%s\\n' "$line"; done < "$MIRROR/${url##*/}"
else
  "''' + REAL["cp"] + '''" "$MIRROR/${url##*/}" "$output"
fi
''')
        payload = b"#!" + os.fsencode(BASH) + b"\nprintf 'squad 99.88.77\\n'\n"
        with tarfile.open(self.mirror / ARCHIVE, "w:xz") as archive:
            entry = tarfile.TarInfo("squad-cli-" + TARGET + "/squad")
            entry.size = len(payload)
            entry.mode = 0o755
            archive.addfile(entry, io.BytesIO(payload))
        self.digest = hashlib.sha256((self.mirror / ARCHIVE).read_bytes()).hexdigest()
        self.checksum(self.digest + "  " + ARCHIVE + "\n")
        if not HASH_PATH:
            raise NotRun("required host tool missing from PATH: sha256sum or shasum")
        (self.bin / HASH_TOOL).symlink_to(HASH_PATH)
        self.env = {
            "PATH": str(self.bin), "HOME": str(self.home), "SHELL": "/bin/bash",
            "SQUAD_BASE_URL": "https://offline.invalid/mirror", "SQUAD_VERSION": VERSION,
            "MIRROR": str(self.mirror), "DOWNLOAD_LOG": str(root / "downloads"),
            "TMPDIR": str(root), "NO_COLOR": "1", "LC_ALL": "C",
        }
        self.system = root / 'system'
        (self.system/'usr/bin').mkdir(parents=True)
        (self.system/'bin').mkdir()
        # Trusted timer fixture, independent of host coreutils/ldd and PATH.
        timer=self.system/'usr/bin/timeout'
        timer.write_text('#!'+sys.executable+'\n'+"""import os,signal,subprocess,sys
assert sys.argv[1:4] == ['-k','1','2']
p=subprocess.Popen(sys.argv[4:],start_new_session=True)
try: result=p.wait(timeout=2)
except subprocess.TimeoutExpired:
    os.killpg(p.pid,signal.SIGKILL);p.wait();result=124
sys.exit(result)
""")
        timer.chmod(0o755)
        self.env['SQUAD_TEST_SYSTEM_ROOT']=str(self.system)
        self.result = None

    def checksum(self, text):
        (self.mirror / (ARCHIVE + ".sha256")).write_text(text)

    def run(self, *args, explicit=True):
        argv = [BASH, str(ROOT / "install.sh")]
        if explicit:
            argv += ["--dir", str(self.dest)]
        self.result = subprocess.run(argv + list(args), env=self.env, text=True,
                                     stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=15)
        return self.result

    def check(self, condition, message):
        if not condition:
            output = self.result.stdout if self.result else ""
            raise AssertionError(message + "\n" + output)

    def installed(self):
        self.check(self.result.returncode == 0, "expected successful install")
        self.check((self.dest / "squad").is_file(), "fake Squad was not installed")
        self.check("command not found" not in self.result.stdout, "undeclared dependency")

    def no_downloads(self):
        self.check(not (self.root / "downloads").exists(), "download happened before refusal")


def test(name, callback):
    global PASS, FAIL, SKIP
    with tempfile.TemporaryDirectory(prefix="squad-installer-unit-") as directory:
        try:
            case = Case(Path(directory))
            callback(case)
        except NotRun as error:
            SKIP += 1
            print("NOT_RUN " + name + ": " + str(error), flush=True)
        except (AssertionError, subprocess.TimeoutExpired) as error:
            FAIL += 1
            print("FAIL " + name + ": " + str(error), flush=True)
        else:
            PASS += 1
            print("PASS " + name, flush=True)


def libc_test(name, callback):
    def linux(case):
        script(case.bin/'uname','case "$1" in -s) echo Linux;; -m) echo x86_64;; esac\n')
        callback(case)
    test(name, linux)


def missing(case, name):
    if name == "xz":
        # Require the external decompressor explicitly, even on a test host
        # whose real tar already has built-in support.
        script(case.bin / "tar", 'if [ "${1:-}" = --version ]; then echo "GNU tar fixture"; exit 0; fi\nexec ' + shlex.quote(REAL["tar"]) + ' "$@"\n')
    (case.bin / name).unlink(missing_ok=True)
    if name == "curl":
        (case.bin / "wget").unlink()
    case.run()
    case.check(case.result.returncode != 0, "missing prerequisite was accepted")
    case.no_downloads()
    case.check(name in case.result.stdout, "missing prerequisite was not named")
    if name == "xz":
        case.check("xz-utils" in case.result.stdout, "missing actionable xz package")


for tool in TOOLS + ("curl", HASH_TOOL):
    test("preflight/" + tool, lambda case, tool=tool: missing(case, tool))
libc_test("preflight/ldd", lambda case: missing(case, "ldd"))


def install(case):
    case.run()
    case.installed()


test("install/only-declared-tools", install)


def embedded_xz(case):
    (case.bin / "xz").unlink(missing_ok=True)
    unpack = "import sys,tarfile; tarfile.open(sys.argv[sys.argv.index('-xJf')+1], 'r:xz').extractall(sys.argv[sys.argv.index('-C')+1])"
    script(case.bin / "tar", 'if [ "${1:-}" = --version ]; then echo "bsdtar fixture libarchive liblzma"; exit 0; fi\nexec ' + shlex.quote(sys.executable) + ' -c ' + shlex.quote(unpack) + ' "$@"\n')
    case.run()
    case.installed()
    case.check(not (case.bin / "xz").exists(), "fixture unexpectedly exposed external xz")


test("install/embedded-xz-without-external-command", embedded_xz)



def native_tar_without_xz(case):
    if not MACOS:
        return
    (case.bin / "xz").unlink()
    case.run()
    case.installed()


if MACOS:
    test("install/macos-system-tar-no-xz", native_tar_without_xz)


def directory_destination(case):
    (case.dest / "squad").mkdir(parents=True)
    case.run()
    case.check(case.result.returncode != 0, "directory destination accepted")
    case.check("is a directory" in case.result.stdout and "--dir" in case.result.stdout,
               "missing directory recovery advice")
    case.check(list(case.dest.iterdir()) == [case.dest / "squad"], "stray staged file")
    case.check(not list((case.dest / "squad").iterdir()), "installed inside directory")


test("install/refuse-directory-destination", directory_destination)




def download_failure(case):
    case.dest.mkdir()
    original = case.dest / "squad"
    script(original, "printf 'squad 1.0.0\\n'\n")
    before = original.read_bytes()
    script(case.bin / "curl", "exit 7\n")
    case.run()
    case.check(case.result.returncode != 0, "failed download accepted")
    case.check("connection/proxy" in case.result.stdout and "--version" in case.result.stdout,
               "missing network recovery advice")
    case.check(original.read_bytes() == before, "failed download replaced existing copy")
    case.check(list(case.dest.iterdir()) == [original], "failed download left staged files")


test("download/failure-keeps-existing-copy", download_failure)


def blocked_profile(case):
    case.env.update(SQUAD_MODIFY_PATH="1", SHELL="/bin/zsh")
    (case.home / ".zshrc").mkdir()
    case.run()
    case.installed()
    case.check("cannot update" in case.result.stdout and "manually" in case.result.stdout,
               "profile failure did not give manual recovery")


test("profile/unwritable-explains-installed-state", blocked_profile)

def checksum_ok(case, value):
    case.checksum(value(case.digest))
    case.run()
    case.installed()


for name, value in (
    ("blank-and-comment-lines", lambda digest: "\n  \n# release checksum\n   # indented comment\n" + digest + "  archive.tar.xz\n"),
    ("first-field", lambda digest: digest + "\t*not-the-downloaded-filename\n"),
    ("digest-only-no-final-newline", lambda digest: digest),
    ("uppercase", lambda digest: digest.upper() + "  archive.tar.xz\n"),
    ("crlf", lambda digest: "# release\r\n" + digest + "  archive.tar.xz\r\n"),
):
    test("checksum/" + name, lambda case, value=value: checksum_ok(case, value))


def checksum_bad(case, value):
    case.checksum(value(case.digest))
    case.run()
    case.check(case.result.returncode != 0, "invalid checksum was accepted")
    case.check(not (case.dest / "squad").exists(), "installed despite invalid checksum")
    case.check("checksum" in case.result.stdout.lower(), "refusal did not explain checksum")


for name, value in (
    ("mismatch", lambda digest: "0" * 64 + "  archive\n"),
    ("63-digits", lambda digest: digest[:-1] + "  archive\n"),
    ("65-digits", lambda digest: digest + "0  archive\n"),
    ("non-hex", lambda digest: "g" + digest[1:] + "  archive\n"),
    ("comments-only", lambda digest: "\n# " + digest + "\n"),
    ("empty", lambda digest: ""),
):
    test("checksum/" + name, lambda case, value=value: checksum_bad(case, value))


def independent_archive_pin(case, valid):
    # The mirror checksum stays valid even when the caller expects another archive.
    case.env["SQUAD_EXPECTED_ARCHIVE_SHA256"] = case.digest if valid else "0" * 64
    case.run()
    if valid:
        case.installed()
    else:
        case.check(case.result.returncode == 1, "wrong independent pin was not refused")
        case.check("independently pinned SHA-256" in case.result.stdout, "missing pin diagnostic")
        case.check(not (case.dest / "squad").exists(), "wrong pinned bytes were installed")


test("checksum/independent-pin-matches", lambda case: independent_archive_pin(case, True))
test("checksum/independent-pin-rejects-valid-sidecar", lambda case: independent_archive_pin(case, False))


def shasum(case):
    (case.bin / HASH_TOOL).unlink()
    # A hostile -c branch makes accidental use of checksum-file verification
    # observable, including shasum's otherwise nonfatal formatting warnings.
    script(case.bin / "shasum", '''printf '%s\\n' "$*" >> "$MIRROR/shasum-args"
case " $* " in *" -c "*) echo 'WARNING: improperly formatted checksum lines' >&2; exit 1;; esac
[ "$1" = -a ] && [ "$2" = 256 ] || exit 1
exec ''' + HASH_COMMAND + ''' "$3"
''')
    case.checksum("\n# comment\n" + case.digest + "  arbitrary-name\n")
    case.run()
    case.installed()
    case.check("WARNING" not in case.result.stdout, "shasum emitted formatting warnings")
    case.check("-c" not in (case.mirror / "shasum-args").read_text().split(), "shasum used -c")


test("checksum/shasum-fallback", shasum)


def quoted_uninstall(case):
    case.dest = case.root / "custom bin 'single' \"double\" $literal"
    case.run()
    case.installed()
    commands = []
    for line in case.result.stdout.splitlines():
        if "--uninstall" not in line:
            continue
        try:
            words = shlex.split(line.strip())
        except ValueError:
            continue
        if "--dir" in words and "--version" in words:
            commands.append(words)
    case.check(bool(commands), "no shell-quoted full uninstall command with --dir and --version")
    words = commands[-1]
    case.check(words[words.index("--dir") + 1] == str(case.dest), "quoted --dir changed value")
    case.check(words[words.index("--version") + 1] == VERSION, "uninstall omitted explicit version")
    # Execute the printed shell command. The curl stub serves this checkout's
    # installer, so a regression in quoting cannot be hidden by shlex alone.
    shutil.copyfile(ROOT / "install.sh", case.mirror / "install.sh")
    line = next(line.strip() for line in reversed(case.result.stdout.splitlines())
                if "--uninstall" in line and "--dir" in line and "--version" in line)
    result = subprocess.run([BASH, "-c", line], env=case.env, text=True,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=15)
    case.check(result.returncode == 0, "printed uninstall command failed:\n" + result.stdout)
    case.check(not (case.dest / "squad").exists(), "printed uninstall did not remove custom install")


test("uninstall/runnable-quoted-custom-dir", quoted_uninstall)


def absent(case, explicit):
    case.run("--uninstall", explicit=explicit)
    if explicit:
        case.check(case.result.returncode == 0, "explicit absent directory was not idempotent")
    else:
        case.check(case.result.returncode != 0, "absent default install silently succeeded")
        case.check("--dir" in case.result.stdout, "absent default install did not advise --dir")
    case.no_downloads()


test("uninstall/default-absent", lambda case: absent(case, False))
test("uninstall/explicit-absent", lambda case: absent(case, True))


def zsh_home(case, modify, location="outside"):
    outside = case.root / "other-home"
    outside.mkdir()
    sentinel = outside / ".zshrc"
    sentinel.write_text("# must remain unchanged\n")
    if location == "traversal":
        zdotdir = str(case.home / ".." / "other-home")
    elif location == "symlink":
        link = case.home / "profile-link"
        link.symlink_to(outside, target_is_directory=True)
        zdotdir = str(link)
    else:
        zdotdir = str(outside)
    case.env.update(SHELL="/bin/zsh", ZDOTDIR=zdotdir, SQUAD_MODIFY_PATH=str(modify))
    case.run()
    case.installed()
    case.check(sentinel.read_text() == "# must remain unchanged\n", "wrote inherited ZDOTDIR outside HOME")
    case.check(str(outside) not in case.result.stdout, "advised profile outside effective HOME")
    case.check(str(case.home / ".zshrc") in case.result.stdout, "did not use effective HOME zsh profile")
    if modify:
        case.check((case.home / ".zshrc").exists(), "effective HOME zsh profile not created")


test("profile/zsh-effective-home-advice", lambda case: zsh_home(case, 0))
test("profile/zsh-effective-home-write", lambda case: zsh_home(case, 1))
test("profile/zsh-traversal", lambda case: zsh_home(case, 1, "traversal"))
test("profile/zsh-symlink", lambda case: zsh_home(case, 1, "symlink"))


def no_home(case):
    outside = case.root / "outside"
    outside.mkdir()
    case.env.pop("HOME")
    case.env.update(SHELL="/bin/zsh", ZDOTDIR=str(outside), SQUAD_MODIFY_PATH="1")
    case.run()
    case.installed()
    case.check(not list(outside.iterdir()), "HOME unset wrote inherited profile")
    case.check(not list(case.home.iterdir()), "HOME unset guessed profile")
    case.check(str(outside) not in case.result.stdout, "HOME unset advised inherited profile")
    case.check("HOME" in case.result.stdout, "HOME unset did not explain manual PATH setup")


test("profile/home-unset-explicit-dir", no_home)


def help_text(case):
    case.run("--help")
    case.check(case.result.returncode == 0, "--help failed without text tools")
    case.check("Usage:" in case.result.stdout, "--help omitted usage")
    case.check("command not found" not in case.result.stdout, "--help needs an undeclared tool")
    case.no_downloads()


test("help/no-cat", help_text)


def platform(case, os_name, arch, libc=None):
    script(case.bin / "uname", 'case "$1" in -s) echo ' + os_name +
           ';; -m) echo ' + arch + ';; esac\n')
    if libc is not None:
        script(case.bin / "ldd", "printf '%s\\n' " + shlex.quote(libc) + "\n")
    case.run()
    case.check(case.result.returncode != 0, "unsupported platform accepted")
    case.check("command not found" not in case.result.stdout, "refusal needs undeclared text tools")
    case.check(any(word in case.result.stdout.lower() for word in ("musl", "glibc", "prebuilt", "unsupported", "sysctl")),
               "missing actionable platform refusal")
    case.no_downloads()


test("platform/unsupported", lambda case: platform(case, "FreeBSD", "x86_64"))
libc_test("platform/musl", lambda case: platform(case, "Linux", "x86_64", "musl libc (x86_64)\nVersion 1.2.5"))
libc_test("platform/old-glibc", lambda case: platform(case, "Linux", "x86_64", "ldd (GNU libc) 2.34"))
test("platform/rosetta-needs-sysctl", lambda case: platform(case, "Darwin", "x86_64"))


def latest(case, fetcher):
    case.env.pop("SQUAD_VERSION")
    case.env.pop("SQUAD_BASE_URL")
    if fetcher == "wget":
        (case.bin / "curl").unlink()
    case.run()
    case.installed()
    case.check(VERSION in case.result.stdout, "latest release redirect not resolved")


test("latest/curl-no-text-tools", lambda case: latest(case, "curl"))
test("latest/wget-no-text-tools", lambda case: latest(case, "wget"))


def api_fallback(case):
    case.env.pop("SQUAD_VERSION")
    case.env.pop("SQUAD_BASE_URL")
    script(case.bin / "curl", '''printf 'curl %s\\n' "$*" >> "$DOWNLOAD_LOG"
output=""; url=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    -fsSLI) exit 1;;
    -o) output="$2"; shift;;
    http*) url="$1";;
  esac
  shift
done
case "$url" in
  https://api.github.com/*)
    printf '%s\\n' '{"draft":false,"tag_name":"v99.88.77","prerelease":false}' > "$output";;
  *) "''' + REAL["cp"] + '''" "$MIRROR/${url##*/}" "$output";;
esac
''')
    case.run()
    case.installed()
    case.check(VERSION in case.result.stdout, "API fallback did not resolve tag_name")


test("latest/api-fallback-no-text-tools", api_fallback)
# Independent read-through regressions: add each before its production fix.
def manual_failure(case, checker):
    text = (ROOT / "docs/install.md").read_text().split("## 📥 Manual archive", 1)[1].split("## From source", 1)[0]
    blocks = [part.split("```", 1)[0] for part in text.split("```bash\n")[1:]]
    for block in blocks:
        for name in ("install", "tar"):
            script(case.bin / name, 'printf mutated >> "$HOME/mutation"\n')
        script(case.bin / "squad", 'exit 0\n')
        script(case.bin / "curl", 'exit ' + ('0' if checker else '1') + '\n')
        for name in ("shasum", "sha256sum"):
            script(case.bin / name, 'exit 1\n')
        result = subprocess.run([BASH, '-c', block], env=case.env, cwd=case.home, capture_output=True, text=True)
        case.check(result.returncode != 0 and not (case.home / 'mutation').exists(), 'manual failure continued into extraction/install')


def bash_guard(case):
    text = (ROOT / 'install.sh').read_text()
    case.check('BASH_VERSION' in text and text.index('BASH_VERSION') < text.index('set -euo pipefail'), 'Bash guard missing before options')
    dash = required_tool('dash')
    result = subprocess.run([dash, str(ROOT / 'install.sh'), '--help'], env=case.env, capture_output=True, text=True)
    case.check(result.returncode != 0 and 'bash' in result.stderr and 'pipefail' not in result.stderr, 'dash did not get retry advice')


def truncation(case):
    text = (ROOT / 'install.sh').read_text()
    last = text.rfind('main "$@"')
    prefix = text[:last] + 'main'
    result = subprocess.run([BASH, '-s', '--', '--uninstall'], input=prefix, env=case.env, capture_output=True, text=True)
    case.check(result.returncode != 0, 'truncated invocation executed')
    case.no_downloads()


test('F1/manual-download-failure', lambda c: manual_failure(c, False))
test('F1/manual-checksum-failure', lambda c: manual_failure(c, True))
test('F6/bash-guard', bash_guard)
test('F9/invocation-truncation', truncation)

def archive_payload(case, version=None, body=None):
    payload = ("#!" + BASH + "\n" + (body or "printf 'squad " + version + "\\n'\n")).encode()
    with tarfile.open(case.mirror / ARCHIVE, 'w:xz') as archive:
        entry = tarfile.TarInfo('squad-cli-' + TARGET + '/squad'); entry.size = len(payload); entry.mode = 0o755
        archive.addfile(entry, io.BytesIO(payload))
    case.checksum(hashlib.sha256((case.mirror / ARCHIVE).read_bytes()).hexdigest()+'  '+ARCHIVE+'\n')


def downgrade(case, old, new='99.88.77'):
    case.dest.mkdir(); target=case.dest/'squad'
    script(target, "printf 'squad " + old + "\\n'\n")
    before=target.read_bytes(); archive_payload(case, version=new); case.env['SQUAD_VERSION']='v'+new
    case.run()
    case.check(case.result.returncode != 0 and target.read_bytes()==before, 'newer installation overwritten')
    case.check('recommended' in case.result.stdout and '--allow-downgrade' in case.result.stdout and 'Cancel' in case.result.stdout, 'downgrade choices incomplete')
    case.run('--allow-downgrade'); case.installed()
    case.check(new in subprocess.check_output([str(target),'--version'],text=True), 'override did not install requested version')


for old,new in [('100.0.0','99.88.77'),('99.89.0','99.88.77'),('99.88.78','99.88.77'),('99.88.77','99.88.77-beta.2'),('99.88.77-beta.10','99.88.77-beta.2'),('99.88.77-beta.x','99.88.77-beta.2')]:
    test('F2/downgrade-'+old,lambda c,old=old,new=new:downgrade(c,old,new))


def cannot_run(case, noexec):
    case.dest.mkdir(); target=case.dest/'squad'; script(target,"printf 'squad 1.0.0\\n'\n"); before=target.read_bytes()
    if noexec:
        script(case.bin/'chmod','exit 0\n')
    else:
        archive_payload(case,body="printf 'loader unavailable\\n' >&2; exit 126\n")
    case.run()
    case.check(case.result.returncode != 0 and target.read_bytes()==before,'unrunnable candidate replaced working install')
    case.check('Installed squad' not in case.result.stdout and ('staged' in case.result.stdout or 'cannot run' in case.result.stdout), 'false success/missing execution diagnostic')
    case.check(list(case.dest.iterdir())==[target], 'staged file left after failed probe')


test('F3/loader-failure',lambda c:cannot_run(c,False))
test('F3/noexec-staging',lambda c:cannot_run(c,True))


def cannot_replace(case, existing):
    target = case.dest / 'squad'
    if existing:
        case.dest.mkdir()
        script(target, "printf 'squad 1.0.0\\n'\n")
        before = target.read_bytes()
    archive_payload(case, body='''
[ "$#" -eq 1 ] && [ "$1" = --version ] || exit 1
printf '%s\\n' "$0" > "$HOME/staged-probe"
printf 'squad 99.88.77\\n'
''')
    case.env['EXPECTED_DEST'] = str(target)
    script(case.bin / 'mv', '''
if [ "$#" -eq 3 ] && [ "$1" = -f ] && [ "$3" = "$EXPECTED_DEST" ]; then
    IFS= read -r staged < "$HOME/staged-probe"
    [ "$2" = "$staged" ] && [ -x "$staged" ] || exit 90
    printf 'replacement attempted\\n' > "$HOME/mv-attempt"
    exit 91
fi
exec ''' + shlex.quote(REAL['mv']) + ''' "$@"
''')
    case.run()
    case.check((case.home / 'mv-attempt').is_file(), 'final mv did not follow a successful staged probe')
    case.check(case.result.returncode != 0 and 'cannot replace' in case.result.stdout
               and 'Installed squad' not in case.result.stdout, 'failed replacement reported success')
    if existing:
        case.check(target.is_file() and target.read_bytes() == before, 'failed mv modified the old binary')
    expected = [target] if existing else []
    case.check(case.dest.is_dir() and list(case.dest.iterdir()) == expected, 'unexpected files in install prefix')
    case.check(not list(case.root.glob('squad-install.*')), 'download directory left after failed mv')


test('F3/replacement-failure-existing', lambda c: cannot_replace(c, True))
test('F3/replacement-failure-fresh-prefix', lambda c: cannot_replace(c, False))


def brew_link(case, uninstall, broken=False, override=False):
    (case.bin/'readlink').symlink_to(required_tool('readlink'))
    managed=case.root/'brew/Cellar/squad/1.0.0/bin/squad'; managed.parent.mkdir(parents=True)
    if not broken:script(managed,"printf 'squad 1.0.0\\n'\n")
    case.dest.mkdir(); link=case.dest/'squad'; link.symlink_to(managed)
    args = ['--uninstall'] if uninstall else []
    if override: args += ['--force-uninstall'] if uninstall else ['--allow-downgrade']
    case.run(*args)
    case.check(case.result.returncode != 0 and link.is_symlink(), 'Homebrew link modified')
    case.check('brew' in case.result.stdout and 'recommended' in case.result.stdout,'package-manager recovery absent')
    case.no_downloads()
    if not broken:case.check('1.0.0' in managed.read_text(),'Homebrew target modified')


test('F4/install-managed-link',lambda c:brew_link(c,False))
test('F4/uninstall-managed-link',lambda c:brew_link(c,True))
test('F4/broken-managed-link',lambda c:brew_link(c,True,True))
test('F4/override-install-managed-link',lambda c:brew_link(c,False,override=True))
test('F4/override-uninstall-managed-link',lambda c:brew_link(c,True,override=True))


def broken_uninstall(case):
    case.dest.mkdir(); target=case.dest/'squad'; script(target,'echo broken >&2; exit 126\n')
    case.run('--uninstall')
    case.check(case.result.returncode != 0 and target.exists(),'broken binary not retained for confirmation')
    case.check('probe failed' in case.result.stdout and '--force-uninstall' in case.result.stdout,'missing probe explanation/override')
    case.run('--uninstall','--force-uninstall')
    case.check(case.result.returncode==0 and not target.exists(),'confirmed broken binary could not be removed')
    case.no_downloads()


test('F8/broken-uninstall-explicit-override',broken_uninstall)

def force_without_probe(case):
    case.dest.mkdir(); target=case.dest/'squad'
    script(target,'printf invoked > "$HOME/probed"; exit 126\n')
    case.run('--uninstall','--force-uninstall')
    case.check(case.result.returncode==0 and not target.exists(), 'forced uninstall failed')
    case.check(not (case.home/'probed').exists(), 'force override still executed broken file')


test('F8/force-skips-broken-probe',force_without_probe)

def unverified_platform(case, os_name, arch, setup=False, musl=False):
    script(case.bin/'uname','case "$1" in -s) echo '+os_name+';; -m) echo '+arch+';; esac\n')
    script(case.bin/'sysctl','echo 0\n')
    if musl:
        script(case.bin/'ldd','echo musl libc\n')
        if setup:script(case.bin/'apt-get','printf called > "$HOME/package-called"; exit 1\n')
    if setup:
        (case.bin/'dirname').symlink_to(required_tool('dirname'))
        case.result=subprocess.run([BASH,str(ROOT/'setup.sh'),'--no-build'],env=case.env,capture_output=True,text=True)
    else:case.run()
    output=case.result.stdout+(getattr(case.result,'stderr','') or '')
    case.check(case.result.returncode!=0 and 'no verified' in output.lower(), 'unsupported route promised verification')
    case.check('./setup.sh' not in output and 'recommended' in output, 'unsupported recovery is a dead end/unlabelled')
    if arch=='aarch64' or musl:case.check('2.0' in output,'missing ARM64/musl plan')
    case.no_downloads()


for name,os_name,arch in [('intel','Darwin','x86_64'),('arm64','Linux','aarch64'),('git-bash','MINGW64_NT','x86_64')]:
    test('F5/installer-'+name,lambda c,o=os_name,a=arch:unverified_platform(c,o,a))
    test('F5/setup-'+name,lambda c,o=os_name,a=arch:unverified_platform(c,o,a,setup=True))
test('F5/musl',lambda c:unverified_platform(c,'Linux','x86_64',musl=True))
test('F5/setup-musl-with-package-manager',lambda c:unverified_platform(c,'Linux','x86_64',setup=True,musl=True))


def labelled_recovery(case, kind):
    if kind=='prerequisite':(case.bin/'tar').unlink()
    elif kind=='checksum':case.checksum('0'*64+'  archive\n')
    elif kind=='download':script(case.bin/'curl','exit 7\n')
    elif kind=='profile':
        case.env['SQUAD_MODIFY_PATH']='1'
        (case.home/('.bash_profile' if MACOS else '.bashrc')).mkdir()
    case.run(*(['--invalid'] if kind=='argument' else []))
    output=case.result.stdout
    case.check('A —' in output and 'B —' in output and output.count('(recommended)')==1,'missing short labelled recommended alternatives')


for kind in ('prerequisite','checksum','download','profile','path','argument'):
    test('F7/choices-'+kind,lambda c,k=kind:labelled_recovery(c,k))

def quoted_bash_retry(case):
    dash=required_tool('dash')
    source=case.root/"installer 'quote' $literal.sh"; shutil.copy2(ROOT/'install.sh',source)
    dest=case.root/"new 'quoted' destination"
    result=subprocess.run([dash,str(source),'--dir',str(dest)],env=case.env,capture_output=True,text=True)
    case.check(result.returncode!=0,'POSIX shell did not refuse')
    line=next(line for line in result.stderr.splitlines() if line.startswith('A —'))
    words=shlex.split(line.split(': ',1)[1])
    case.check(words==['bash',str(source),'--dir',str(dest)],'Bash retry lost quoting or arguments')
    result=subprocess.run(words,env=case.env,capture_output=True,text=True)
    case.check(result.returncode==0 and (dest/'squad').exists(),'printed Bash retry did not work')


test('F6/exact-quoted-retry',quoted_bash_retry)

def forced_env_directory(case):
    case.dest.mkdir(); target=case.dest/'squad'; target.write_text('confirmed broken copy')
    case.env['SQUAD_INSTALL_DIR']=str(case.dest)
    case.run('--uninstall','--force-uninstall',explicit=False)
    case.check(case.result.returncode != 0 and target.exists(), 'inherited directory authorized unprobed removal')
test('N2/force-requires-cli-directory',forced_env_directory)


def aliased_brew_parent(case):
    (case.bin/'readlink').symlink_to(required_tool('readlink'))
    managed=case.root/'brew/Cellar/squad/1/bin/squad'; managed.parent.mkdir(parents=True)
    script(managed,"printf 'squad 1.0.0\\n'\n")
    alias=case.root/'brew-bin-alias'; alias.symlink_to(managed.parent)
    case.dest.mkdir(); link=case.dest/'squad'; link.symlink_to(alias/'squad')
    case.run('--allow-downgrade')
    case.check(case.result.returncode != 0 and link.is_symlink() and 'brew upgrade squad' in case.result.stdout,'aliased Homebrew parent replaced')
test('F4/aliased-target-parent',aliased_brew_parent)


def manual_success_path(case):
    text=(ROOT/'docs/install.md').read_text().split('## 📥 Manual archive',1)[1].split('## From source',1)[0]
    for block in [part.split('```',1)[0] for part in text.split('```bash\n')[1:]]:
        for name in ('curl','shasum','sha256sum','tar','install','squad'):
            script(case.bin/name,'exit 0\n')
        target=case.home/'.local/bin/squad'; target.parent.mkdir(parents=True,exist_ok=True); script(target,'exit 0\n')
        result=subprocess.run([BASH,'-c',block+'\ncase "$PATH" in "$HOME/.local/bin:"*) exit 0;; *) exit 9;; esac'],env=case.env,cwd=case.home,capture_output=True,text=True)
        case.check(result.returncode==0,'successful manual recipe lost caller PATH')
test('N1/manual-success-retains-path',manual_success_path)

def missing_default_advice(case):
    case.run('--uninstall', explicit=False)
    case.check(case.result.returncode != 0 and 'brew uninstall squad' in case.result.stdout and 'command -v squad' in case.result.stdout, 'missing default copy lacks origin-aware choices')
test('F7/missing-default-origin-advice',missing_default_advice)

def retry_secrecy(case):
    source=(ROOT/'install.sh').read_bytes()
    cut=source[:source.rfind(b'main "$@"')]+b'main'
    secret='sk-retirement-test-secret-1234567890'
    case.env.update(SQUAD_BASE_URL='https://mirror.invalid/?token='+secret,SQUAD_INSTALL_DIR=str(case.dest))
    result=subprocess.run([BASH,'-s','--','--version',secret],input=cut,env=case.env,capture_output=True)
    output=(result.stdout+result.stderr).decode()
    case.check(result.returncode != 0 and secret not in output,'retry leaked token argument')
    case.check('SQUAD_BASE_URL' in output and 'SQUAD_INSTALL_DIR' in output and 'set again' in output,'retry did not explain temporary environment')
    case.run('--dry-run')
    case.check(case.result.returncode == 0 and secret not in case.result.stdout,'mirror display leaked token')
test('retry/token-and-temporary-environment',retry_secrecy)

def wrapped_retry_tokens(case):
    dash=required_tool('dash')
    grep_path=required_tool('grep')
    source=(ROOT/'install.sh').read_bytes()
    cut=source[:source.rfind(b'main "$@"')]+b'main'
    forms=[('ghp_'+'A'*36,lambda token:'--version='+token),
           ('eyJ'+'B'*30+'.payload.signature',lambda token:'--version='+token),
           ('C'*40,lambda token:'https://download.invalid/'+token+'/archive'),
           ('D'*40,lambda token:'--dir=https://download.invalid/'+token+'/archive'),
           ('E'*40,lambda token:'--version='+token),
           ('F'*40+'.opaque-segment',lambda token:'--version='+token),
           ('G'*40+'.opaque-segment',lambda token:'--version=prefix('+token+')'),
           ('H'*40+'.opaque-segment',lambda token:'--dir='+token+'/archive'),
           ('I'*40+'.opaque-segment',lambda token:'--version={value:'+token+'}'),
           ('J'*20+'.'+'K'*20,lambda token:'--version='+token)]
    output=''
    for token,wrap in forms:
        result=subprocess.run([BASH,'-s','--',wrap(token)],input=cut,env=case.env,capture_output=True)
        case.check(result.returncode!=0,'truncation unexpectedly succeeded')
        text=(result.stdout+result.stderr).decode();output+=text
        guard=subprocess.run([dash,str(ROOT/'install.sh'),wrap(token)],env=case.env,capture_output=True)
        case.check(guard.returncode!=0,'POSIX retry unexpectedly succeeded')
        output+=(guard.stdout+guard.stderr).decode()
        case.check(output.count(token)==0,'wrapped retry token appeared in log')
    log=case.root/'retry-captured.log';log.write_text(output)
    for token,_ in forms:
        grep=subprocess.run([grep_path,'-F','-c','--',token,str(log)],capture_output=True,text=True)
        case.check(grep.returncode==1 and grep.stdout.strip()=='0','fixed-string captured-log grep must have zero token matches')
    print('Wrapped retry credential forms: '+str(len(forms))+'; captured-log token matches: 0; POSIX guard exercised: '+str(bool(dash)))
test('retry/wrapped-token-log-zero-matches',wrapped_retry_tokens)

def libc_fixture(case, family, stray=False, setup=False):
    script(case.bin/'uname','case "$1" in -s) echo Linux;; -m) echo x86_64;; esac\n')
    outputs={'glibc':'ldd (GNU libc) 2.43','musl':'musl libc (x86_64)\nVersion 1.2.5','unknown':'ldd: runtime library unknown'}
    script(case.bin/'ldd','printf probe >> "$HOME/libc-probes"\nprintf "%s\\n" '+shlex.quote(outputs[family])+'\n')
    fixture_lib=case.root/'lib';fixture_lib.mkdir()
    if stray:(fixture_lib/'ld-musl-x86_64.so.1').write_text('unrelated installed musl loader')
    # The historical /lib regression is reproduced without touching the host.
    # Current fixed tool locations are virtualized by SQUAD_TEST_SYSTEM_ROOT;
    # the production script is otherwise unchanged.
    source=ROOT/('setup.sh' if setup else 'install.sh')
    text=source.read_text().replace('/lib/ld-musl-*',shlex.quote(str(fixture_lib))+'/ld-musl-*')
    selected=case.root/source.name;selected.write_text(text)
    if setup:
        (case.bin/'dirname').symlink_to(required_tool('dirname'))
        script(case.bin/'id','echo 0\n')
        script(case.bin/'apt-get','printf reached > "$HOME/package-called"; exit 42\n')
        args=['--yes','--no-build']
    else:
        target='x86_64-unknown-linux-gnu';name='squad-cli-'+target+'.tar.xz'
        payload=b'#!'+os.fsencode(BASH)+b"\nprintf 'squad 99.88.77\\n'\n"
        with tarfile.open(case.mirror/name,'w:xz') as archive:
            member=tarfile.TarInfo('squad-cli-'+target+'/squad');member.size=len(payload);member.mode=0o755
            archive.addfile(member,io.BytesIO(payload))
        digest=hashlib.sha256((case.mirror/name).read_bytes()).hexdigest()
        (case.mirror/(name+'.sha256')).write_text(digest+'  '+name+'\n')
        args=['--dir',str(case.dest)]
    case.result=subprocess.run([BASH,str(selected),*args],env=case.env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=15)
    if family=='glibc':
        if setup:case.check(case.result.returncode==42 and (case.home/'package-called').exists(),'glibc setup did not reach the mocked package manager')
        else:case.installed()
    else:
        case.check(case.result.returncode!=0 and not (case.dest/'squad').exists(),'unknown/musl runtime installed anyway')
        case.check(not (case.home/'package-called').exists(),'unsupported setup ran package manager')
        case.no_downloads()
        if family=='musl':case.check('musl' in case.result.stdout and '2.0' in case.result.stdout,'true musl refusal lost its plain explanation')
        else:case.check('cannot determine' in case.result.stdout.lower() and 'recommended' in case.result.stdout,'unknown runtime guessed or lacked next steps')
    case.check((case.home/'libc-probes').exists(),'PATH ldd probe was bypassed by host filesystem inspection')

for setup in (False,True):
    prefix='setup-libc/' if setup else 'libc/'
    for label,family,stray in [('glibc-only','glibc',False),('musl-only','musl',False),('glibc-with-stray-musl-loader','glibc',True),('neither-detectable','unknown',False)]:
        test(prefix+label,lambda c,f=family,s=stray,z=setup:libc_fixture(c,f,s,z))

def bounded_libc(case, mode, setup):
    script(case.bin/'uname','case "$1" in -s) echo Linux;; -m) echo x86_64;; esac\n')
    selected=case.root/('setup.sh' if setup else 'install.sh')
    selected.write_text((ROOT/selected.name).read_text())
    if setup:
        (case.bin/'dirname').symlink_to(required_tool('dirname'))
        script(case.bin/'id','echo 0\n')
        script(case.bin/'apt-get','printf reached > "$HOME/package-called"; exit 42\n')
    trusted=case.system/'usr/bin/ldd'
    good='printf "ldd (GNU libc) 2.43\\n"\n'
    script(case.bin/'ldd',good)
    if mode in ('trusted-before-path','bin-before-path'):
        if mode=='bin-before-path':trusted=case.system/'bin/ldd'
        script(trusted,good)
        script(case.bin/'ldd','printf called > "$HOME/untrusted-called"; while :; do :; done\n')
    elif mode=='trusted-order':
        script(trusted,good)
        script(case.system/'bin/ldd','echo musl libc\n')
        script(case.bin/'ldd','echo musl libc\n')
    elif mode=='timeout':script(case.bin/'ldd','while :; do :; done\n')
    elif mode=='banner-then-hang':script(case.bin/'ldd',good+'while :; do :; done\n')
    elif mode=='unknown-first-line':script(case.bin/'ldd','printf "unknown runtime\\nldd (GNU libc) 2.43\\n"\n')
    elif mode=='failed-gnu':script(case.bin/'ldd',good+'exit 1\n')
    elif mode=='no-trusted-timer':(case.system/'usr/bin/timeout').unlink()
    args=['--yes','--no-build'] if setup else ['--dry-run','--dir',str(case.dest)]
    started=time.monotonic()
    p=subprocess.Popen([BASH,str(selected),*args],env=case.env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,start_new_session=True)
    try:output,_=p.communicate(timeout=5)
    except subprocess.TimeoutExpired:
        os.killpg(p.pid,signal.SIGKILL);p.communicate()
        raise AssertionError('libc probe exceeded five-second external deadline')
    case.result=subprocess.CompletedProcess(p.args,p.returncode,output)
    case.check(time.monotonic()-started<5,'libc probe was unbounded')
    if mode in ('trusted-before-path','bin-before-path','trusted-order','path-fallback'):
        case.check(p.returncode==(42 if setup else 0),'trusted/fallback GNU probe was not accepted')
        case.check(not (case.home/'untrusted-called').exists(),'untrusted PATH ldd ran despite a fixed-location probe')
    else:
        case.check(p.returncode!=0 and 'cannot determine' in output.lower() and '(recommended)' in output and 'C —' in output,'failed/unknown/timed-out libc guessed or lacked recovery choices')
        case.no_downloads()
        case.check(not (case.home/'package-called').exists(),'package manager ran after unclassified libc')
    case.check(not (case.dest/'squad').exists(),'probe-only case installed anything')

def mac_never_probes(case, setup):
    script(case.bin/'uname','case "$1" in -s) echo Darwin;; -m) echo arm64;; esac\n')
    for path in (case.bin/'ldd',case.system/'usr/bin/ldd',case.system/'usr/bin/timeout'):
        script(path,'printf called > "$HOME/linux-probe-called"; exit 91\n')
    selected=case.root/('setup.sh' if setup else 'install.sh')
    selected.write_text((ROOT/selected.name).read_text())
    if setup:
        (case.bin/'dirname').symlink_to(required_tool('dirname'))
        script(case.bin/'id','echo 0\n')
        script(case.bin/'xcode-select','exit 0\n')
        script(case.bin/'brew','printf reached > "$HOME/mac-brew-called"; exit 42\n')
    args=['--yes','--no-build'] if setup else ['--dry-run','--dir',str(case.dest)]
    case.result=subprocess.run([BASH,str(selected),*args],env=case.env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=5)
    case.check(not (case.home/'linux-probe-called').exists(),'macOS executed Linux ldd/timer probe')
    case.check(case.result.returncode==(42 if setup else 0),'macOS route did not reach its expected action')
for setup in (False,True):
    test(('setup-libc/' if setup else 'libc/')+'macos-never-probes',lambda c,z=setup:mac_never_probes(c,z))

for setup in (False,True):
    for mode in ('trusted-before-path','bin-before-path','trusted-order','path-fallback','timeout','banner-then-hang','unknown-first-line','failed-gnu','no-trusted-timer'):
        test(('setup-libc/' if setup else 'libc/')+mode,lambda c,m=mode,z=setup:bounded_libc(c,m,z))

print("\nOffline installer contracts: %d passed, %d failed, %d skipped" % (PASS, FAIL, SKIP))
if SKIP:
    print("Required coverage incomplete: restore the named host tools and rerun scripts/test-installer-unit.sh.", flush=True)
sys.exit(1 if FAIL or SKIP else 0)
PY
