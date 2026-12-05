//! Specific repairs for every setup failure construction site.
pub const REPAIRS: &[(&str, &str)] = &[
    (
        "Scan needs explicit approval; no checks sent.",
        "Review the exact scan maximum. Choose a free scan or explicitly authorize the paid scan.",
    ),
    (
        "Injected setup fault",
        "Review the saved setup state before continuing. Retry only after the setup issue is resolved.",
    ),
    (
        "Scan changed; return and review a fresh quote. No further checks sent.",
        "Return to the scan review and read the new maximum before approving.",
    ),
    (
        "The provider is rate limiting this request.",
        "Wait for the provider to accept checks again, then retry the free account check.",
    ),
    (
        "OpenRouter returned an unreadable account check response.",
        "Check provider availability and retry the free account check.",
    ),
    (
        "OpenRouter's account check service is temporarily unavailable.",
        "Keep the setup settings and try the free account check again once the service is available.",
    ),
    (
        "OpenRouter could not complete this account check.",
        "Check the OpenRouter account and provider status, then retry the free account check.",
    ),
    (
        "Network request failed during the free account check.",
        "Check connectivity to OpenRouter and retry the free account check.",
    ),
    (
        "The validated key cannot be saved safely. Choose session-only or use another key.",
        "The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup.",
    ),
    (
        "Cannot create a private key file. Choose another file or session-only.",
        "The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup.",
    ),
    (
        "Cannot save the validated key. Choose another file or session-only.",
        "The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup.",
    ),
    (
        "Cannot atomically save the validated key. Choose another file or session-only.",
        "The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup.",
    ),
    (
        "Cannot read the existing settings to preserve them. Choose another file or session-only.",
        "The validated key remains in memory; existing settings are kept. Choose a writable regular file or session-only in the destination choices, then retry. No model checks start until the key can be retained in the chosen way. Esc or q exits setup.",
    ),
    (
        "Cannot read model availability choices.",
        "Use a working interactive terminal at least 80 columns by 24 rows, then restart squad setup. The key is only in memory. Enter explicitly saves it and exits, p opens paid consent without saving, and Esc or q exits without saving.",
    ),
    (
        "Cannot draw model availability choices.",
        "Use a working interactive terminal at least 80 columns by 24 rows, then restart squad setup. The key is only in memory. Enter explicitly saves it and exits, p opens paid consent without saving, and Esc or q exits without saving.",
    ),
    (
        "The parent path is not a directory. Choose another file or continue session-only.",
        "Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice.",
    ),
    (
        "The settings file is read-only. Choose another file or continue session-only.",
        "Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice.",
    ),
    (
        "This input file cannot store private settings. Choose another file or continue session-only.",
        "Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice.",
    ),
    (
        "The settings directory is read-only. Choose another file or continue session-only.",
        "Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice.",
    ),
    (
        "Choose a regular settings file, or continue session-only.",
        "Before any provider checks, Enter or s keeps the key in memory for this session. Press p to choose a regular readable file in a writable directory; private creation and atomic replacement are checked before scanning. Esc or q exits without changing the original input file. F1 explains the selected choice.",
    ),
    (
        "Cannot draw judge recovery choices.",
        "Use a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room.",
    ),
    (
        "Cannot draw exhausted member recovery.",
        "Use a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room.",
    ),
    (
        "Cannot draw judge selection.",
        "Use a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room.",
    ),
    (
        "Cannot read exhausted recovery input.",
        "Check terminal input in a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room.",
    ),
    (
        "Cannot read judge selection.",
        "Check terminal input in a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room.",
    ),
    (
        "Cannot read judge recovery choices.",
        "Check terminal input in a working interactive terminal at least 80 columns by 24 rows. Your saved room, members and retained trees remain available. Resume with squad -r, then reopen the recovery choice. After reopening, Enter chooses the highlighted action; Esc or q returns without changing the saved room.",
    ),
    (
        "Judge repair requires an active room.",
        "Resume an active saved room with squad -r <session-id>, then choose Change the judge from its failed PRD. The existing members and saved trees are kept; Esc or q returns without changing the judge.",
    ),
    (
        "Cannot draw setup choices.",
        "Use a working interactive terminal at least 80 columns by 24 rows, then restart squad setup. Nothing is saved until you explicitly choose to save. Continue setup is the safe default when the choices can be displayed.",
    ),
    (
        "Cannot read setup choices.",
        "Check terminal input and restart squad setup. Nothing is saved until you explicitly choose to save. Enter or Esc keeps editing when the choices can accept input; q explicitly quits setup.",
    ),
    (
        "Cannot create configuration directory.",
        "Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry.",
    ),
    (
        "Cannot create private configuration.",
        "Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry.",
    ),
    (
        "Cannot draw catalog update.",
        "Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later.",
    ),
    (
        "Cannot draw model picker.",
        "Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later.",
    ),
    (
        "Cannot draw setup scan.",
        "Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later.",
    ),
    (
        "Cannot draw setup.",
        "Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later.",
    ),
    (
        "Cannot prepare existing settings privately.",
        "Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry.",
    ),
    (
        "Cannot read catalog input.",
        "Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later.",
    ),
    (
        "Cannot read configuration file.",
        "Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry.",
    ),
    (
        "Cannot read existing settings; choose a new --env-file for setup.",
        "Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry.",
    ),
    (
        "Cannot read picker input.",
        "Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later.",
    ),
    (
        "Cannot read price-check input.",
        "Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later.",
    ),
    (
        "Cannot read scan input.",
        "Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later.",
    ),
    (
        "Cannot read setup input.",
        "Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later.",
    ),
    (
        "Cannot replace configuration.",
        "Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry.",
    ),
    (
        "Cannot save configuration.",
        "Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry.",
    ),
    (
        "Cannot start setup screen.",
        "Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later.",
    ),
    (
        "Cannot start setup terminal.",
        "Run setup in a real interactive terminal at least 80 columns by 24 rows. Check terminal input/output, then restart squad setup. Nothing is saved until setup finishes or you explicitly save the key and try later.",
    ),
    (
        "Could not reach OpenRouter; check connectivity and retry.",
        "Open Quit setup choices with Esc, check connectivity and system TLS with squad doctor --online, then restart setup. This check has not saved a new key; existing settings are kept.",
    ),
    (
        "Existing settings need repair. Run squad setup --env-file with a new writable file path.",
        "Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry.",
    ),
    (
        "HTTP client unavailable.",
        "Open Quit setup choices with Esc, check connectivity and system TLS with squad doctor --online, then restart setup. This check has not saved a new key; existing settings are kept.",
    ),
    (
        "Invalid candidate nick.",
        "The catalog contains an invalid member name. Refresh with squad catalog and restart setup using valid catalog entries. Nothing was saved.",
    ),
    (
        "Invalid configuration path.",
        "Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry.",
    ),
    (
        "Invalid key format.",
        "Paste a valid key without spaces, then press Enter. This check has not saved a new key; existing settings are kept. Esc opens Quit setup choices; Continue setup is selected.",
    ),
    (
        "Invalid key response; retry.",
        "The provider did not return a usable key check. Press Enter to check again after the provider recovers, or open Quit setup choices with Esc.",
    ),
    (
        "Invalid provider URL.",
        "Open Quit setup choices with Esc and correct OPENROUTER_BASE_URL to an HTTP or HTTPS endpoint without a username or password. Restart setup after correcting the endpoint.",
    ),
    (
        "Key rejected; create or paste another key.",
        "Paste a valid key without spaces, then press Enter. This check has not saved a new key; existing settings are kept. Esc opens Quit setup choices; Continue setup is selected.",
    ),
    (
        "No free models available; retry catalog update.",
        "Run squad doctor --online to check catalog access, then restart squad setup. Choose available free models or explicitly approve a paid scan when offered.",
    ),
    (
        "Paste a key without whitespace.",
        "Paste a valid key without spaces, then press Enter. This check has not saved a new key; existing settings are kept. Esc opens Quit setup choices; Continue setup is selected.",
    ),
    (
        "Provider error; try again.",
        "The provider did not return a usable key check. Press Enter to check again after the provider recovers, or open Quit setup choices with Esc.",
    ),
    (
        "Rate limited; wait and try again.",
        "Wait for the provider retry time before pressing Enter again. Esc exits without saving; retrying immediately may hit the same limit.",
    ),
    (
        "Setup destination must be a regular configuration file; choose --env-file with a writable file path.",
        "Keep the existing private settings file unchanged. Choose a new writable file with squad setup --env-file <new-file>, or repair the directory permissions and retry.",
    ),
];
pub fn repair(cause: &str) -> Option<&'static str> {
    REPAIRS
        .iter()
        .find(|(known, _)| cause.starts_with(known.trim_end_matches('.')))
        .map(|(_, fix)| *fix)
}
