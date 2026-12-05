# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_squad_global_optspecs
    string join \n json plain quiet theme= expert guided no-ping ping r/resume= env-file= data-dir= bus-log= bus-log-bodies no-catalog-update mcp-http= h/help V/version
end

function __fish_squad_needs_command
    # Figure out if the current invocation already has a command.
    set -l cmd (commandline -opc)
    set -e cmd[1]
    argparse -s (__fish_squad_global_optspecs) -- $cmd 2>/dev/null
    or return
    if set -q argv[1]
        # Also print the command, so this can be used to figure out what it is.
        echo $argv[1]
        return 1
    end
    return 0
end

function __fish_squad_using_subcommand
    set -l cmd (__fish_squad_needs_command)
    test -z "$cmd"
    and return 1
    contains -- $cmd[1] $argv
end

complete -c squad -n "__fish_squad_needs_command" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_needs_command" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_needs_command" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_needs_command" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_needs_command" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_needs_command" -l mcp-http -d 'Serve MCP over authenticated HTTP (shortcut for mcp --http ADDR)' -r
complete -c squad -n "__fish_squad_needs_command" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_needs_command" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_needs_command" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_needs_command" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_needs_command" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_needs_command" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_needs_command" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_needs_command" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_needs_command" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_needs_command" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_needs_command" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_needs_command" -f -a "completions" -d 'Generate a shell completion script without configuration or provider calls'
complete -c squad -n "__fish_squad_needs_command" -f -a "man" -d 'Print the squad manual page in roff format'
complete -c squad -n "__fish_squad_needs_command" -f -a "modes" -d 'List available modes without configuration or provider calls'
complete -c squad -n "__fish_squad_needs_command" -f -a "run" -d 'Create a plan without opening the interactive screen'
complete -c squad -n "__fish_squad_needs_command" -f -a "theme" -d 'List themes or create a custom TOML theme'
complete -c squad -n "__fish_squad_needs_command" -f -a "setup" -d 'Set up an OpenRouter key and choose a team of models'
complete -c squad -n "__fish_squad_needs_command" -f -a "mcp" -d 'Serve tools to MCP clients using standard input/output or authenticated HTTP'
complete -c squad -n "__fish_squad_needs_command" -f -a "ping" -d 'Check model reachability and review paid checks before they start'
complete -c squad -n "__fish_squad_needs_command" -f -a "send" -d 'Send one message to a saved session without opening the screen'
complete -c squad -n "__fish_squad_needs_command" -f -a "export" -d 'Export saved conversation or contest results without starting model calls'
complete -c squad -n "__fish_squad_needs_command" -f -a "catalog" -d 'List free models from the local cache or public catalog'
complete -c squad -n "__fish_squad_needs_command" -f -a "models" -d 'List the configured models in team order'
complete -c squad -n "__fish_squad_needs_command" -f -a "sessions" -d 'List, rename or delete saved sessions (files are kept unless requested)'
complete -c squad -n "__fish_squad_needs_command" -f -a "doctor" -d 'Check local setup and show a labelled result and fix for each problem'
complete -c squad -n "__fish_squad_needs_command" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c squad -n "__fish_squad_using_subcommand completions" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand completions" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand completions" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand completions" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand completions" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand completions" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand completions" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand completions" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand completions" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand completions" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand completions" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand completions" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand completions" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand completions" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand completions" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand completions" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand man" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand man" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand man" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand man" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand man" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand man" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand man" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand man" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand man" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand man" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand man" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand man" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand man" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand man" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand man" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand man" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand modes" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand modes" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand modes" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand modes" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand modes" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand modes" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand modes" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand modes" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand modes" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand modes" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand modes" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand modes" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand modes" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand modes" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand modes" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand modes" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -f -a "plan" -d 'Draft, critique and revise a plan, then save a product requirements document'
complete -c squad -n "__fish_squad_using_subcommand run; and not __fish_seen_subcommand_from plan help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l max-usd -d 'Hard complete-chain ceiling in USD, retained when resuming' -r
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l file -d 'Read the goal from a UTF-8 file; - reads stdin (default: goal argument)' -r -F
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -s o -l output -d 'Output file ending in -prd.md (default: saved result path)' -r -F
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l yes-paid -d 'Compatibility flag for --yes; paid approval above the threshold requires --max-usd'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l yes -d 'Approve above-threshold stages headlessly with --max-usd (terminals still prompt)'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l start-over -d 'Start a new chain in a new session, retaining the previous job and its results'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from plan" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from help" -f -a "plan" -d 'Draft, critique and revise a plan, then save a product requirements document'
complete -c squad -n "__fish_squad_using_subcommand run; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -f -a "list" -d 'Print built-in and custom theme names without opening a room'
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -f -a "new" -d 'Create a TOML starter without replacing an existing file'
complete -c squad -n "__fish_squad_using_subcommand theme; and not __fish_seen_subcommand_from list new help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from list" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -l from -d 'Built-in palette to inherit and copy into the starter' -r
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from new" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from help" -f -a "list" -d 'Print built-in and custom theme names without opening a room'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from help" -f -a "new" -d 'Create a TOML starter without replacing an existing file'
complete -c squad -n "__fish_squad_using_subcommand theme; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c squad -n "__fish_squad_using_subcommand setup" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand setup" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand setup" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand setup" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand setup" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand setup" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand setup" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand setup" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand setup" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand setup" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand setup" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand setup" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand setup" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand setup" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand setup" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand setup" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand mcp" -l http -l mcp-http -d 'Listen on this loopback HTTP address (default: standard input/output)' -r
complete -c squad -n "__fish_squad_using_subcommand mcp" -l allow-path -d 'Allow mode tools to read files under this directory (repeatable; default: working directory only)' -r -F
complete -c squad -n "__fish_squad_using_subcommand mcp" -l token-file -d 'Private HTTP token file (default: generated in session data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand mcp" -l public-url -d 'Client-facing HTTPS /mcp URL behind a TLS proxy (required for OAuth)' -r
complete -c squad -n "__fish_squad_using_subcommand mcp" -l oauth-issuer -d 'External OAuth issuer that signs access tokens for this server' -r
complete -c squad -n "__fish_squad_using_subcommand mcp" -l oauth-audience -d 'Dedicated OAuth access-token audience for Squad' -r
complete -c squad -n "__fish_squad_using_subcommand mcp" -l oauth-subject -d 'Exact owner subject authorized to use this single-owner room' -r
complete -c squad -n "__fish_squad_using_subcommand mcp" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand mcp" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand mcp" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand mcp" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand mcp" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand mcp" -l allow-self-confirm -d 'Allow MCP clients to approve pending runs and dispatch direct reviews above the confirmation threshold'
complete -c squad -n "__fish_squad_using_subcommand mcp" -l allow-remote -d 'Explicitly permit a non-loopback listener. Keep bearer authentication and use TLS off-host'
complete -c squad -n "__fish_squad_using_subcommand mcp" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand mcp" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand mcp" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand mcp" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand mcp" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand mcp" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand mcp" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand mcp" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand mcp" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand mcp" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand mcp" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand ping" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand ping" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand ping" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand ping" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand ping" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand ping" -l yes -d 'Approve the exact quote shown for this run'
complete -c squad -n "__fish_squad_using_subcommand ping" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand ping" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand ping" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand ping" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand ping" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand ping" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand ping" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand ping" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand ping" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand ping" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand ping" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand send" -l max-usd -d 'Hard complete job ceiling in USD; ordinary replies use an exact quote; skips startup model checks' -r
complete -c squad -n "__fish_squad_using_subcommand send" -l tournament-entry-tokens -d 'Limit tokens per tournament entry (default: configured limit; range: 256..8192)' -r
complete -c squad -n "__fish_squad_using_subcommand send" -l confirm-question -d 'Approve the exact pending Question review in the selected session' -r
complete -c squad -n "__fish_squad_using_subcommand send" -l cancel-question -d 'Cancel the pending Question review in the selected session' -r
complete -c squad -n "__fish_squad_using_subcommand send" -l file -d 'Read the message from a UTF-8 file; - reads stdin (default: message argument)' -r -F
complete -c squad -n "__fish_squad_using_subcommand send" -l quote -d 'Quote up to 12 saved messages by sequence number' -r
complete -c squad -n "__fish_squad_using_subcommand send" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand send" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand send" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand send" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand send" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand send" -l yes-paid -d 'Explicitly approve paid headless work above the confirmation threshold; ceilings still apply'
complete -c squad -n "__fish_squad_using_subcommand send" -l yes -d 'Approve one shown question quote without prompting, within the daily limit and --max-usd'
complete -c squad -n "__fish_squad_using_subcommand send" -l verbose -d 'Include additional progress; internal event payloads require --json'
complete -c squad -n "__fish_squad_using_subcommand send" -l no-wait -d 'Save the message and exit before replies finish (default: wait for replies)'
complete -c squad -n "__fish_squad_using_subcommand send" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand send" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand send" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand send" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand send" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand send" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand send" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand send" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand send" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand send" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand send" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "room" -d 'Save the session transcript as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "debate" -d 'Save a debate result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "grill" -d 'Save a grill result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "tournament" -d 'Save a tournament result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "census" -d 'Save a census result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "crosscheck" -d 'Save a crosscheck result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "survey" -d 'Save a survey result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "probe" -d 'Save a probe result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "forge" -d 'Save a forge result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "tune" -d 'Save a tune result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "bass_ackwards_prd" -d 'Save a bass ackwards prd result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "forecast" -d 'Save a forecast result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "decide" -d 'Save a decide result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "negotiate" -d 'Save a negotiate result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "blow_it_up" -d 'Save a blow it up result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "negative_nancy" -d 'Save a negative nancy result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "readback" -d 'Save a readback result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "debug" -d 'Save a debug result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "trace" -d 'Save a trace result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "rank" -d 'Save a rank result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and not __fish_seen_subcommand_from room debate grill tournament census crosscheck survey probe forge tune bass_ackwards_prd forecast decide negotiate blow_it_up negative_nancy readback debug trace rank help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from room" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debate" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from grill" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tournament" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from census" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from crosscheck" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from survey" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from probe" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forge" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from tune" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from bass_ackwards_prd" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from forecast" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from decide" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negotiate" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from blow_it_up" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from negative_nancy" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from readback" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from debug" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from trace" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -s o -l output -d 'Write UTF-8 markdown to that path and print the resulting path' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from rank" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "room" -d 'Save the session transcript as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "debate" -d 'Save a debate result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "grill" -d 'Save a grill result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "tournament" -d 'Save a tournament result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "census" -d 'Save a census result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "crosscheck" -d 'Save a crosscheck result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "survey" -d 'Save a survey result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "probe" -d 'Save a probe result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "forge" -d 'Save a forge result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "tune" -d 'Save a tune result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "bass_ackwards_prd" -d 'Save a bass ackwards prd result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "forecast" -d 'Save a forecast result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "decide" -d 'Save a decide result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "negotiate" -d 'Save a negotiate result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "blow_it_up" -d 'Save a blow it up result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "negative_nancy" -d 'Save a negative nancy result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "readback" -d 'Save a readback result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "debug" -d 'Save a debug result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "trace" -d 'Save a trace result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "rank" -d 'Save a rank result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand export; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -l refresh -d 'Ignore both one-day caches (the off switch still wins)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -f -a "prove" -d 'Validate ballot, attack, ruling and revise contracts; use --json for the catalog patch'
complete -c squad -n "__fish_squad_using_subcommand catalog; and not __fish_seen_subcommand_from prove help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l max-usd -d 'Maximum proof spend in USD (default: 0 for free models; required for paid models)' -r
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l free -d 'Test current free models without paid generations'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l cheap -d 'Include models with combined input/output text cost at most $2 per million tokens'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from prove" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from help" -f -a "prove" -d 'Validate ballot, attack, ruling and revise contracts; use --json for the catalog patch'
complete -c squad -n "__fish_squad_using_subcommand catalog; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c squad -n "__fish_squad_using_subcommand models" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand models" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand models" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand models" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand models" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand models" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand models" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand models" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand models" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand models" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand models" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand models" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand models" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand models" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand models" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand models" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -f -a "recover" -d 'Resolve an interrupted deletion before reopening the session'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -f -a "list" -d 'List saved sessions (also the default for `squad sessions`)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -f -a "rename" -d 'Change a display name without rewriting conversation history'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -f -a "rename-member" -d 'Rename a saved Tournament selector or its replacement'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -f -a "delete" -d 'Delete conversation data, retaining daily spend and exported files'
complete -c squad -n "__fish_squad_using_subcommand sessions; and not __fish_seen_subcommand_from recover list rename rename-member delete help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l action -d 'Restore an uncommitted deletion, finish cleanup, or decide later' -r -f -a "restore\t''
finish\t''
later\t''"
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l with-files -d 'Finish removing saved files from a committed deletion'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from recover" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from list" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from rename-member" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l yes -d 'Confirm deletion without a terminal prompt (required for scripts)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l with-files -d 'Also remove files inside the session directory; external exports stay'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from delete" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from help" -f -a "recover" -d 'Resolve an interrupted deletion before reopening the session'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from help" -f -a "list" -d 'List saved sessions (also the default for `squad sessions`)'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from help" -f -a "rename" -d 'Change a display name without rewriting conversation history'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from help" -f -a "rename-member" -d 'Rename a saved Tournament selector or its replacement'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from help" -f -a "delete" -d 'Delete conversation data, retaining daily spend and exported files'
complete -c squad -n "__fish_squad_using_subcommand sessions; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c squad -n "__fish_squad_using_subcommand doctor" -l theme -d 'Colour theme (default: configured theme or automatic; see squad theme list)' -r
complete -c squad -n "__fish_squad_using_subcommand doctor" -s r -l resume -d 'Resume the newest session, or use -r <id> / --resume <id> for a UUID or unique prefix' -r
complete -c squad -n "__fish_squad_using_subcommand doctor" -l env-file -d 'Load this environment file (default: project .env, then user config)' -r -F
complete -c squad -n "__fish_squad_using_subcommand doctor" -l data-dir -d 'Use this data directory (default: SQUAD_DATA_DIR or platform data directory)' -r -F
complete -c squad -n "__fish_squad_using_subcommand doctor" -l bus-log -d 'Write message delivery diagnostics as JSON lines (default: no file)' -r -F
complete -c squad -n "__fish_squad_using_subcommand doctor" -l env -d 'Additionally print every supported variable, its default, effective nonsecret value, and source'
complete -c squad -n "__fish_squad_using_subcommand doctor" -l online -d 'Check free OpenRouter catalog and key endpoints (never generate)'
complete -c squad -n "__fish_squad_using_subcommand doctor" -l setup-status -d 'Append a stable SQUAD_DOCTOR_STATUS=ready|missing_api_key|failed line for installers'
complete -c squad -n "__fish_squad_using_subcommand doctor" -l json -d 'Emit versioned JSON for programs; never prompt'
complete -c squad -n "__fish_squad_using_subcommand doctor" -l plain -d 'Avoid fullscreen and show headless alternatives (also SQUAD_PLAIN=1)'
complete -c squad -n "__fish_squad_using_subcommand doctor" -l quiet -d 'Suppress human command output and progress (JSON results remain available)'
complete -c squad -n "__fish_squad_using_subcommand doctor" -l expert -d 'Use compact decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand doctor" -l guided -d 'Show guided decision menus (default: saved preference)'
complete -c squad -n "__fish_squad_using_subcommand doctor" -l no-ping -l skip-ping -d 'Skip startup reachability requests (default: configured ping policy)'
complete -c squad -n "__fish_squad_using_subcommand doctor" -l ping -l force-ping -d 'Check every model even if it passed recently (default: reuse recent checks)'
complete -c squad -n "__fish_squad_using_subcommand doctor" -l bus-log-bodies -d 'Include human-visible message bodies in bus diagnostics; requires --bus-log'
complete -c squad -n "__fish_squad_using_subcommand doctor" -l no-catalog-update -d 'Disable catalog network requests (also SQUAD_CATALOG=off in config or environment)'
complete -c squad -n "__fish_squad_using_subcommand doctor" -s h -l help -d 'Print help'
complete -c squad -n "__fish_squad_using_subcommand doctor" -s V -l version -d 'Print version'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "completions" -d 'Generate a shell completion script without configuration or provider calls'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "man" -d 'Print the squad manual page in roff format'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "modes" -d 'List available modes without configuration or provider calls'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "run" -d 'Create a plan without opening the interactive screen'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "theme" -d 'List themes or create a custom TOML theme'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "setup" -d 'Set up an OpenRouter key and choose a team of models'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "mcp" -d 'Serve tools to MCP clients using standard input/output or authenticated HTTP'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "ping" -d 'Check model reachability and review paid checks before they start'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "send" -d 'Send one message to a saved session without opening the screen'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "export" -d 'Export saved conversation or contest results without starting model calls'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "catalog" -d 'List free models from the local cache or public catalog'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "models" -d 'List the configured models in team order'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "sessions" -d 'List, rename or delete saved sessions (files are kept unless requested)'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "doctor" -d 'Check local setup and show a labelled result and fix for each problem'
complete -c squad -n "__fish_squad_using_subcommand help; and not __fish_seen_subcommand_from completions man modes run theme setup mcp ping send export catalog models sessions doctor help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from run" -f -a "plan" -d 'Draft, critique and revise a plan, then save a product requirements document'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from theme" -f -a "list" -d 'Print built-in and custom theme names without opening a room'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from theme" -f -a "new" -d 'Create a TOML starter without replacing an existing file'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "room" -d 'Save the session transcript as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "debate" -d 'Save a debate result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "grill" -d 'Save a grill result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "tournament" -d 'Save a tournament result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "census" -d 'Save a census result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "crosscheck" -d 'Save a crosscheck result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "survey" -d 'Save a survey result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "probe" -d 'Save a probe result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "forge" -d 'Save a forge result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "tune" -d 'Save a tune result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "bass_ackwards_prd" -d 'Save a bass ackwards prd result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "forecast" -d 'Save a forecast result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "decide" -d 'Save a decide result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "negotiate" -d 'Save a negotiate result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "blow_it_up" -d 'Save a blow it up result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "negative_nancy" -d 'Save a negative nancy result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "readback" -d 'Save a readback result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "debug" -d 'Save a debug result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "trace" -d 'Save a trace result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from export" -f -a "rank" -d 'Save a rank result by run ID as Markdown'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from catalog" -f -a "prove" -d 'Validate ballot, attack, ruling and revise contracts; use --json for the catalog patch'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from sessions" -f -a "recover" -d 'Resolve an interrupted deletion before reopening the session'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from sessions" -f -a "list" -d 'List saved sessions (also the default for `squad sessions`)'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from sessions" -f -a "rename" -d 'Change a display name without rewriting conversation history'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from sessions" -f -a "rename-member" -d 'Rename a saved Tournament selector or its replacement'
complete -c squad -n "__fish_squad_using_subcommand help; and __fish_seen_subcommand_from sessions" -f -a "delete" -d 'Delete conversation data, retaining daily spend and exported files'
