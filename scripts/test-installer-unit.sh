#!/usr/bin/env bash
# Offline installer contracts. Only a tiny shell fixture is executed; no release
# binaries, providers, network, Docker or compilation are involved.
set -euo pipefail
ROOT=$(cd "${BASH_SOURCE[0]%/*}/.." && pwd)
exec python3 - "$ROOT" "$BASH" <<'PY'
import hashlib
import io
import os
import platform
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tarfile
import tempfile

ROOT = Path(sys.argv[1])
BASH = str(Path(sys.argv[2]).resolve())
MACOS = platform.system() == "Darwin"
TOOLS = ("uname", "mkdir", "mktemp", "rm", "cp", "mv", "chmod", "tar", "xz")
if not MACOS:
    TOOLS += ("ldd",)
REAL = {name: shutil.which(name) for name in TOOLS}
# xz is deliberately unavailable on stock macOS. Keep its negative contract
# using a harmless placeholder; native libarchive must never invoke it.
if MACOS and not REAL["xz"]:
    REAL["xz"] = "/usr/bin/false"
HASH_TOOL = "sha256sum" if shutil.which("sha256sum") else "shasum"
HASH_PATH = shutil.which(HASH_TOOL)
if not HASH_PATH:
    raise SystemExit("test host needs sha256sum or shasum (macOS: /usr/bin/shasum)")
HASH_COMMAND = shlex.quote(HASH_PATH) + (" -a 256" if HASH_TOOL == "shasum" else "")
VERSION = "v99.88.77"
TARGET = "aarch64-apple-darwin" if MACOS else "x86_64-unknown-linux-gnu"
ARCHIVE = "squad-cli-" + TARGET + ".tar.xz"
PASS = 0
FAIL = 0
SKIP = 0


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
                raise RuntimeError("test host needs " + name)
            (self.bin / name).symlink_to(path)
        (self.bin / "bash").symlink_to(BASH)
        # Every installer subprocess sees only this whitelist. In particular,
        # none of awk/sed/grep/head/tail/cut/tr/ls/basename/dirname/touch/cat exists.
        os_name, arch = ("Darwin", "arm64") if MACOS else ("Linux", "x86_64")
        script(self.bin / "uname", 'case "$1" in -s) echo ' + os_name +
               ';; -m) echo ' + arch + ';; *) exit 1;; esac\n')
        if not MACOS:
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
case "$url" in
  https://offline.invalid/redirect/*)
    printf '  HTTP/1.1 302 Found\r\n  Location: %s\r\n' "${WGET_LOCATION}/${url##*/}" >&2
    exit 8;;
esac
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
        (self.bin / HASH_TOOL).symlink_to(HASH_PATH)
        self.env = {
            "PATH": str(self.bin), "HOME": str(self.home), "SHELL": "/bin/bash",
            "SQUAD_BASE_URL": "https://offline.invalid/mirror", "SQUAD_VERSION": VERSION,
            "MIRROR": str(self.mirror), "DOWNLOAD_LOG": str(root / "downloads"),
            "TMPDIR": str(root), "NO_COLOR": "1", "LC_ALL": "C",
        }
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
    global PASS, FAIL
    with tempfile.TemporaryDirectory(prefix="squad-installer-unit-") as directory:
        case = Case(Path(directory))
        try:
            callback(case)
        except (AssertionError, subprocess.TimeoutExpired) as error:
            FAIL += 1
            print("FAIL " + name + ": " + str(error), flush=True)
        else:
            PASS += 1
            print("PASS " + name, flush=True)


def libc_test(name, callback):
    global SKIP
    if MACOS:
        SKIP += 1
        print("SKIP " + name + ": skipped on macOS: needs ldd", flush=True)
    else:
        test(name, callback)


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
if MACOS:
    libc_test("preflight/ldd", lambda case: missing(case, "ldd"))


def install(case):
    case.run()
    case.installed()
    log = Path(case.env["DOWNLOAD_LOG"]).read_text()
    case.check(log.count("--proto =https --proto-redir =https") == 2,
               "curl should require HTTPS for downloads and redirects")


test("install/only-declared-tools", install)


def insecure_mirror(case, fetcher):
    if fetcher == "wget":
        (case.bin / "curl").unlink()
    case.env["SQUAD_BASE_URL"] = "http://offline.invalid/mirror"
    for args in [(), ("--dry-run",)]:
        case.run(*args)
        case.check(case.result.returncode != 0, "accepted an HTTP mirror by default")
        case.check("SQUAD_INSTALL_ALLOW_INSECURE=1" in case.result.stdout, "missing opt-in instructions")
        case.no_downloads()
    case.env["SQUAD_INSTALL_ALLOW_INSECURE"] = "true"
    case.run()
    case.check(case.result.returncode != 0, "accepted a value other than 1")
    case.no_downloads()
    case.env["SQUAD_INSTALL_ALLOW_INSECURE"] = "1"
    case.run()
    case.installed()
    log = Path(case.env["DOWNLOAD_LOG"]).read_text()
    case.check(log.count("http://offline.invalid/mirror/") == 2, "expected HTTP archive and checksum fetches")


def wget_redirect(case, location, accepted):
    (case.bin / "curl").unlink()
    case.env["SQUAD_BASE_URL"] = "https://offline.invalid/redirect"
    case.env["WGET_LOCATION"] = location
    case.run()
    log = Path(case.env["DOWNLOAD_LOG"]).read_text()
    if accepted:
        case.installed()
        case.check(log.count("https://offline.invalid/mirror/") == 2, "HTTPS redirects were not followed")
    else:
        case.check(case.result.returncode != 0, "accepted an HTTP redirect")
        case.check("HTTPS is required" in case.result.stdout, "missing downgrade diagnostic")
        case.check(location not in log, "attempted an HTTP download")


test("transport/curl-insecure-mirror-opt-in", lambda case: insecure_mirror(case, "curl"))
test("transport/wget-insecure-mirror-opt-in", lambda case: insecure_mirror(case, "wget"))
test("transport/wget-https-redirect", lambda case: wget_redirect(case, "/mirror", True))
test("transport/wget-http-redirect", lambda case: wget_redirect(case, "http://offline.invalid/mirror", False))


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
    original.write_text("existing copy")
    script(case.bin / "curl", "exit 7\n")
    case.run()
    case.check(case.result.returncode != 0, "failed download accepted")
    case.check("connection/proxy" in case.result.stdout and "--version" in case.result.stdout,
               "missing network recovery advice")
    case.check(original.read_text() == "existing copy", "failed download replaced existing copy")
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
    if os_name == "FreeBSD" or (os_name == "Linux" and arch == "aarch64"):
        case.check("Recommended:" in case.result.stdout, "missing recommended platform choice")
        case.check("no model charge" in case.result.stdout, "missing explicit model charge state")
        case.check("3. Exit; nothing was installed" in case.result.stdout, "missing way out")
        case.check("&& ./setup.sh" not in case.result.stdout, "unsupported source route still recommended")
    case.no_downloads()


test("platform/linux-arm", lambda case: platform(case, "Linux", "aarch64"))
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
print("\nOffline installer contracts: %d passed, %d failed, %d skipped" % (PASS, FAIL, SKIP))
sys.exit(1 if FAIL else 0)
PY
