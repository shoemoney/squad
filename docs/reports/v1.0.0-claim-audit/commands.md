# ⌨️ Branch-wide literal invocation audit

Primary release-source declarations plus the previously captured 47 help pages. Supported spelling is distinct from runtime or surrounding-prose certification. Historical unsupported proposals are visibly labelled in their page.

| Quoted invocation | Document line | Declaration lines | Verdict |
|:--|:--|:--|:--|
| squad --no-ping | CHANGELOG.md:440 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:40 (--no-ping) | true on trunk |
| squad --ping | CHANGELOG.md:440 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:48 (--ping) | true on trunk |
| squad -r | CHANGELOG.md:759 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad -r &lt;id&gt; | CHANGELOG.md:804 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad -r &lt;session-id&gt; | CHANGELOG.md:806 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad catalog | CHANGELOG.md:21 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad catalog --refresh | CHANGELOG.md:442 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:296 (--refresh) | true on trunk |
| squad catalog prove | CHANGELOG.md:21 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad catalog prove --free&#124;--cheap&#124;&lt;model ids&gt; | CHANGELOG.md:364 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:997 (--cheap); args.rs:994 (--free) | true on trunk |
| squad completions | CHANGELOG.md:149 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor | CHANGELOG.md:151 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor --env | CHANGELOG.md:520 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:323 (--env) | true on trunk |
| squad doctor --online | CHANGELOG.md:758 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:326 (--online) | true on trunk |
| squad help --help | CHANGELOG.md:508 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:7 (--help) | true on trunk |
| squad man | CHANGELOG.md:149 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad modes | CHANGELOG.md:214 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad run plan | CHANGELOG.md:66 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send | CHANGELOG.md:24 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions &#91;--json&#93; | CHANGELOG.md:748 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json) | true on trunk |
| squad setup | CHANGELOG.md:441 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad theme list | CHANGELOG.md:387 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad theme new &lt;name&gt; --from &lt;built-in&gt; | CHANGELOG.md:387 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:979 (--from) | true on trunk |
| squad --version | README.md:34 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad -r | README.md:73 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad -r &lt;session-id&gt; | README.md:89 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad &lt;command&gt; --help | README.md:545 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:7 (--help) | true on trunk |
| squad catalog | README.md:520 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad completions bash | README.md:523 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor | README.md:509 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export | README.md:519 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad help | README.md:527 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad man | README.md:524 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad mcp | README.md:481 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad models | README.md:521 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad modes | README.md:233 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad run | README.md:445 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad run plan | README.md:445 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send | README.md:445 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send &#x27;@all What should this release include?&#x27; --yes --json | README.md:541 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json); args.rs:385 (--yes) | true on trunk |
| squad sessions | README.md:90 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup | README.md:61 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup --env-file /absolute/private/squad.conf | README.md:71 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:54 (--env-file) | true on trunk |
| squad theme list | README.md:355 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad theme new NAME | README.md:355 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor --json --quiet | docs/accessibility-and-scripting.md:52 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json); args.rs:23 (--quiet) | true on trunk |
| squad models --json --quiet | docs/accessibility-and-scripting.md:51 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json); args.rs:23 (--quiet) | true on trunk |
| squad run plan &#x27;Build a service where all requests are accepted without authentication.&#x27; --json -o service-prd.md | docs/accessibility-and-scripting.md:53 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json) | true on trunk |
| squad send --file message.txt --json --quiet | docs/accessibility-and-scripting.md:48 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:379 (--file); args.rs:17 (--json); args.rs:23 (--quiet) | true on trunk |
| squad sessions --json --quiet | docs/accessibility-and-scripting.md:50 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json); args.rs:23 (--quiet) | true on trunk |
| SQUAD_ALIAS_CACHE_TTL_SECONDS=0 squad send &#x27;@claude hello&#x27; | docs/alias-cache.md:18 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad models | docs/alias-cache.md:22 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad ... --help | docs/cli-offline-examples.md:39 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:7 (--help) | true on trunk |
| squad completions bash | docs/cli-offline-examples.md:47 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad completions fish | docs/cli-offline-examples.md:48 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad completions zsh | docs/cli-offline-examples.md:47 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad man | docs/cli-offline-examples.md:48 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send &#x27;/stop&#x27; --json | docs/cli-offline-examples.md:69 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json) | true on trunk |
| squad send &#x27;@member0 $grill&#x27; --yes --json | docs/cli-offline-examples.md:29 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json); args.rs:385 (--yes) | true on trunk |
| squad send &#x27;@member0 Build a database service&#x27; | docs/cli-offline-examples.md:28 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --no-catalog-update catalog | docs/cli.md:1705 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:66 (--no-catalog-update) | true on trunk |
| squad --theme my-theme | docs/cli.md:480 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:26 (--theme) | true on trunk |
| squad -r                  Resume the newest session | docs/cli.md:94 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad -r &lt;session-id&gt;     Resume a selected session | docs/cli.md:95 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad -r &lt;session-id&gt; export room -o transcript.md | docs/cli.md:798 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad -r &lt;session-id&gt; mcp | docs/cli.md:638 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad -r &lt;session-id&gt; send &#x27;@all hello&#x27; --json | docs/cli.md:712 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json) | true on trunk |
| squad catalog | docs/cli.md:1663 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad catalog --refresh | docs/cli.md:1704 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:296 (--refresh) | true on trunk |
| squad catalog help | docs/cli.md:1669 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad catalog prove | docs/cli.md:1668 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad catalog prove --cheap --max-usd 0.25 | docs/cli.md:1750 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:997 (--cheap); args.rs:1003 (--max-usd) | true on trunk |
| squad catalog prove --free | docs/cli.md:1749 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:994 (--free) | true on trunk |
| squad catalog prove vendor/model --max-usd 0.05 | docs/cli.md:1751 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:1003 (--max-usd) | true on trunk |
| squad completions | docs/cli.md:107 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad completions bash &gt; squad.bash | docs/cli.md:143 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad completions fish &gt; squad.fish | docs/cli.md:145 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad completions zsh &gt; _squad | docs/cli.md:144 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor | docs/cli.md:98 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor              Check setup without opening a room | docs/cli.md:98 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor --env | docs/cli.md:2104 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:323 (--env) | true on trunk |
| squad doctor --online | docs/cli.md:2105 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:326 (--online) | true on trunk |
| squad export | docs/cli.md:719 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export bass_ackwards_prd | docs/cli.md:734 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export bass_ackwards_prd &lt;contest-id&gt; | docs/cli.md:1235 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export blow_it_up | docs/cli.md:738 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export blow_it_up &lt;contest-id&gt; | docs/cli.md:1395 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export census | docs/cli.md:728 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export census &lt;contest-id&gt; | docs/cli.md:995 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export crosscheck | docs/cli.md:729 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export crosscheck &lt;contest-id&gt; | docs/cli.md:1035 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export debate | docs/cli.md:725 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export debate &lt;contest-id&gt; | docs/cli.md:875 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export debug | docs/cli.md:741 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export debug &lt;contest-id&gt; | docs/cli.md:1515 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export decide | docs/cli.md:736 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export decide &lt;contest-id&gt; | docs/cli.md:1315 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export forecast | docs/cli.md:735 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export forecast &lt;contest-id&gt; | docs/cli.md:1275 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export forge | docs/cli.md:732 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export forge &lt;contest-id&gt; | docs/cli.md:1155 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export grill | docs/cli.md:726 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export grill &lt;contest-id&gt; | docs/cli.md:915 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export help | docs/cli.md:744 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export negative_nancy | docs/cli.md:739 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export negative_nancy &lt;contest-id&gt; | docs/cli.md:1435 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export negotiate | docs/cli.md:737 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export negotiate &lt;contest-id&gt; | docs/cli.md:1355 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export probe | docs/cli.md:731 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export probe &lt;contest-id&gt; | docs/cli.md:1115 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export rank | docs/cli.md:743 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export rank &lt;contest-id&gt; | docs/cli.md:1595 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export readback | docs/cli.md:740 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export readback &lt;contest-id&gt; | docs/cli.md:1475 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export room | docs/cli.md:724 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export survey | docs/cli.md:730 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export survey &lt;contest-id&gt; | docs/cli.md:1075 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export tournament | docs/cli.md:727 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export tournament &lt;contest-id&gt; | docs/cli.md:955 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export trace | docs/cli.md:742 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export trace &lt;contest-id&gt; | docs/cli.md:1555 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export tune | docs/cli.md:733 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export tune &lt;contest-id&gt; | docs/cli.md:1195 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad help | docs/cli.md:2112 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad man | docs/cli.md:59 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad man &gt; squad.1 | docs/cli.md:185 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad mcp | docs/cli.md:570 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad mcp --http 127.0.0.1:8790 --public-url https://squad.example/mcp --oauth-issuer https://issuer.example --oauth-audience squad --oauth-subject owner | docs/cli.md:640 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:340 (--http); args.rs:358 (--oauth-audience); args.rs:355 (--oauth-issuer); args.rs:361 (--oauth-subject); args.rs:352 (--public-url) | true on trunk |
| squad mcp --http 127.0.0.1:8790 --token-file /private/token | docs/cli.md:639 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:340 (--http); args.rs:349 (--token-file) | true on trunk |
| squad models | docs/cli.md:1804 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad modes | docs/cli.md:192 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad modes --json | docs/cli.md:226 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json) | true on trunk |
| squad run | docs/cli.md:233 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad run help | docs/cli.md:239 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad run plan | docs/cli.md:238 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad run plan &#x27;Build a task service&#x27; -o service-prd.md | docs/cli.md:272 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad run plan --file goal.txt --json | docs/cli.md:314 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:379 (--file); args.rs:17 (--json) | true on trunk |
| squad send | docs/cli.md:97 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send &#x27;@all hello&#x27; | docs/cli.md:97 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send &#x27;@all hello&#x27;   Send to the newest session | docs/cli.md:97 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions | docs/cli.md:96 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions            List sessions and their ids | docs/cli.md:96 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions delete | docs/cli.md:1852 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions delete &lt;ID&gt; | docs/cli.md:2187 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions delete &lt;short-id&gt; | docs/cli.md:1890 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions delete &lt;short-id&gt; --yes | docs/cli.md:1890 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:385 (--yes) | true on trunk |
| squad sessions delete &lt;short-id&gt; --yes --json | docs/cli.md:2012 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json); args.rs:385 (--yes) | true on trunk |
| squad sessions delete &lt;short-id&gt; --yes --with-files | docs/cli.md:1891 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:1084 (--with-files); args.rs:385 (--yes) | true on trunk |
| squad sessions delete SESSION_ID --yes --json | docs/cli.md:2198 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json); args.rs:385 (--yes) | true on trunk |
| squad sessions delete SESSION_ID --yes --with-files | docs/cli.md:2200 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:1084 (--with-files); args.rs:385 (--yes) | true on trunk |
| squad sessions help | docs/cli.md:1853 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions list | docs/cli.md:1850 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions list --json | docs/cli.md:1888 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json) | true on trunk |
| squad sessions rename | docs/cli.md:1851 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions rename &lt;ID&gt; &lt;NAME&gt; | docs/cli.md:2186 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions rename &lt;short-id&gt; &quot;Project notes&quot; | docs/cli.md:1889 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions rename &lt;short-id&gt; &quot;Project notes&quot; --json | docs/cli.md:1970 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json) | true on trunk |
| squad sessions rename SESSION_ID &quot;Project notes&quot; --json | docs/cli.md:2197 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json) | true on trunk |
| squad setup | docs/cli.md:529 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup --env-file ~/.config/squad/.env | docs/cli.md:563 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:54 (--env-file) | true on trunk |
| squad theme | docs/cli.md:77 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad theme help | docs/cli.md:368 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad theme list | docs/cli.md:77 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad theme new | docs/cli.md:367 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad theme new my-theme --from dracula | docs/cli.md:403 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:979 (--from) | true on trunk |
| squad -r &lt;ID&gt; | docs/data-compatibility.md:47 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions | docs/data-compatibility.md:46 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --version | docs/demo.md:3 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| SQUAD_DAILY_MAX_USD=0.05 squad --data-dir &quot;$HOME/squad-demo/real-take-01&quot; --theme dark | docs/demo/walkthrough.md:50 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:57 (--data-dir); args.rs:26 (--theme) | true on trunk |
| SQUAD_DAILY_MAX_USD=0.05 squad --data-dir &quot;$HOME/squad-demo/real-take-01&quot; --theme dark -r | docs/demo/walkthrough.md:58 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:57 (--data-dir); args.rs:26 (--theme) | true on trunk |
| squad --version | docs/demo/walkthrough.md:49 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad --env-file /absolute/private/squad.conf mcp | docs/getting-started.md:44 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:54 (--env-file) | true on trunk |
| squad --version | docs/getting-started.md:11 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad -r | docs/getting-started.md:129 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor | docs/getting-started.md:46 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions | docs/getting-started.md:128 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup | docs/getting-started.md:17 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup --env-file /absolute/private/squad.conf | docs/getting-started.md:44 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:54 (--env-file) | true on trunk |
| squad --help | docs/homebrew.md:18 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:7 (--help) | true on trunk |
| squad --version | docs/homebrew.md:17 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad doctor | docs/install-proof/README.md:28 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --help | docs/install.md:60 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:7 (--help) | true on trunk |
| squad --version | docs/install.md:59 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad setup | docs/install.md:177 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send | docs/live-smoke-2026-11-27-v0.2.0.md:5 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send --yes --json | docs/live-smoke-2026-11-27-v0.2.0.md:52 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json); args.rs:385 (--yes) | true on trunk |
| squad sessions | docs/mcp-clients.md:133 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup | docs/mcp-clients.md:7 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup --env-file /absolute/private/squad.conf | docs/mcp-clients.md:9 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:54 (--env-file) | true on trunk |
| squad --data-dir /new/path mcp | docs/mcp.md:415 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:57 (--data-dir) | true on trunk |
| squad --data-dir /same/path --resume | docs/mcp.md:418 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:57 (--data-dir); args.rs:51 (--resume) | true on trunk |
| squad --mcp-http 127.0.0.1:8790 | docs/mcp.md:297 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:69 (--mcp-http) | true on trunk |
| squad catalog | docs/mcp.md:215 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor --online | docs/mcp.md:221 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:326 (--online) | true on trunk |
| squad mcp | docs/mcp.md:9 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad mcp --allow-path /path/to/project | docs/mcp.md:237 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:346 (--allow-path) | true on trunk |
| squad mcp --http 127.0.0.1:8790 | docs/mcp.md:298 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:340 (--http) | true on trunk |
| squad send | docs/mcp.md:5 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup | docs/mcp.md:19 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup --env-file /absolute/private/squad.conf | docs/mcp.md:21 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:54 (--env-file) | true on trunk |
| squad --no-catalog-update catalog | docs/model-catalog.md:58 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:66 (--no-catalog-update) | true on trunk |
| squad catalog | docs/model-catalog.md:37 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad catalog --refresh | docs/model-catalog.md:57 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:296 (--refresh) | true on trunk |
| squad catalog prove --cheap --max-usd 0.25 | docs/model-catalog.md:38 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:997 (--cheap); args.rs:1003 (--max-usd) | true on trunk |
| squad catalog prove --free | docs/model-catalog.md:37 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:994 (--free) | true on trunk |
| squad catalog prove vendor/model --max-usd 0.05 | docs/model-catalog.md:40 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:1003 (--max-usd) | true on trunk |
| squad doctor | docs/model-catalog.md:59 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad modes | docs/modes/README.md:3 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad -r | docs/offline-fixture.md:228 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor --setup-status | docs/onboarding-checklist.md:62 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:329 (--setup-status) | true on trunk |
| squad setup | docs/onboarding-checklist.md:7 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup --env-file /absolute/private/squad.conf | docs/onboarding-checklist.md:9 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:54 (--env-file) | true on trunk |
| squad --version | docs/plans/v0.7.0-on-ramp.md:98 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad doctor | docs/plans/v0.7.0-on-ramp.md:48 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor | docs/prd/01-product-overview.md:72 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export | docs/prd/01-product-overview.md:94 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export census &#91;id&#93; | docs/prd/01-product-overview.md:392 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export crosscheck &#91;id&#93; | docs/prd/01-product-overview.md:412 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export grill &#91;id&#93; | docs/prd/01-product-overview.md:372 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export probe &#91;id&#93; | docs/prd/01-product-overview.md:448 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export room&#124;debate&#124;tournament&#124;grill&#124;census&#124;crosscheck&#124;survey&#124;probe &#91;id&#93; &#91;-o file&#93; | docs/prd/01-product-overview.md:202 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export survey &#91;id&#93; | docs/prd/01-product-overview.md:430 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export tournament &#91;id&#93; | docs/prd/01-product-overview.md:350 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad models | docs/prd/01-product-overview.md:96 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send | docs/prd/01-product-overview.md:21 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send &quot;&lt;message&gt;&quot; &#91;--quote &lt;seq&gt;...&#93; &#91;--yes&#93; &#91;--json&#93; &#91;--no-wait&#93; | docs/prd/01-product-overview.md:230 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json); args.rs:394 (--no-wait); args.rs:382 (--quote); args.rs:385 (--yes) | true on trunk |
| squad send --yes | docs/prd/01-product-overview.md:166 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:385 (--yes) | true on trunk |
| squad doctor | docs/prd/02-message-protocol-store-and-bus.md:273 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad models | docs/prd/02-message-protocol-store-and-bus.md:3038 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send --yes | docs/prd/02-message-protocol-store-and-bus.md:894 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:385 (--yes) | true on trunk |
| squad doctor | docs/prd/04-agents-and-openrouter.md:69 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad models | docs/prd/04-agents-and-openrouter.md:69 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --bus-log &lt;file&gt; &#91;--bus-log-bodies&#93; | docs/prd/05-foundations-room-api-and-cli.md:911 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:60 (--bus-log); args.rs:63 (--bus-log-bodies) | true on trunk |
| squad -r | docs/prd/05-foundations-room-api-and-cli.md:524 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad -r &lt;session-id&gt; | docs/prd/05-foundations-room-api-and-cli.md:525 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor | docs/prd/05-foundations-room-api-and-cli.md:321 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor --env | docs/prd/05-foundations-room-api-and-cli.md:414 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:323 (--env) | true on trunk |
| squad doctor --online | docs/prd/05-foundations-room-api-and-cli.md:869 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:326 (--online) | true on trunk |
| squad doctor &#91;--env&#93; | docs/prd/05-foundations-room-api-and-cli.md:884 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:323 (--env) | true on trunk |
| squad export | docs/prd/05-foundations-room-api-and-cli.md:829 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export room&#124;debate&#124;tournament&#124;grill&#124;census&#124;crosscheck&#124;survey&#124;probe &#91;id&#93; &#91;-o file&#93; | docs/prd/05-foundations-room-api-and-cli.md:832 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad mcp | docs/prd/05-foundations-room-api-and-cli.md:869 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad models | docs/prd/05-foundations-room-api-and-cli.md:521 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send | docs/prd/05-foundations-room-api-and-cli.md:580 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send &quot;&lt;message&gt;&quot; &#91;--quote &lt;seq&gt;...&#93; &#91;--yes&#93; &#91;--json&#93; &#91;--no-wait&#93; | docs/prd/05-foundations-room-api-and-cli.md:766 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json); args.rs:394 (--no-wait); args.rs:382 (--quote); args.rs:385 (--yes) | true on trunk |
| squad send --no-wait | docs/prd/05-foundations-room-api-and-cli.md:580 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:394 (--no-wait) | true on trunk |
| squad sessions | docs/prd/05-foundations-room-api-and-cli.md:859 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions &#91;--json&#93; | docs/prd/05-foundations-room-api-and-cli.md:862 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json) | true on trunk |
| squad doctor | docs/prd/06-tui-ratatui.md:620 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad export grill | docs/prd/08-contests-debate-tournament-grill-census-crosscheck-survey-probe.md:1142 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send | docs/prd/08-contests-debate-tournament-grill-census-crosscheck-survey-probe.md:355 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send --yes | docs/prd/08-contests-debate-tournament-grill-census-crosscheck-survey-probe.md:361 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:385 (--yes) | true on trunk |
| squad --bus-log &lt;file&gt; | docs/prd/10-hardening-and-launch.md:188 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:60 (--bus-log) | true on trunk |
| squad doctor | docs/prd/10-hardening-and-launch.md:49 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor --env | docs/prd/10-hardening-and-launch.md:294 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:323 (--env) | true on trunk |
| squad export | docs/prd/10-hardening-and-launch.md:247 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad models | docs/prd/10-hardening-and-launch.md:155 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send | docs/prd/10-hardening-and-launch.md:200 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send --yes | docs/prd/10-hardening-and-launch.md:200 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:385 (--yes) | true on trunk |
| squad send | docs/prd/11-new-modes.md:86 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send &quot;/answer ...&quot; | docs/prd/11-new-modes.md:86 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send | docs/prd/12-tune-and-bass-ackwards.md:72 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --bus-log | docs/prd/decisions.md:81 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:60 (--bus-log) | true on trunk |
| squad debug bus | docs/prd/decisions.md:3 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | false-fixed |
| squad export | docs/prd/decisions.md:43 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send | docs/prd/decisions.md:81 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad serve | docs/prd/decisions.md:3 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | false-fixed |
| squad tui | docs/prd/decisions.md:3 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | false-fixed |
| squad export grill | docs/prd/milestones/M6-hardening.md:111 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send --yes | docs/prd/milestones/M6-hardening.md:184 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:385 (--yes) | true on trunk |
| squad export &lt;mode&gt; &lt;id&gt; | docs/prd/milestones/M8-new-modes.md:400 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send | docs/prd/milestones/M8-new-modes.md:60 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send | docs/prd/milestones/M9-tune-and-bass-ackwards.md:16 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send | docs/prd/open-questions.md:9 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad run plan | docs/pricing-and-limits.md:13 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send | docs/pricing-and-limits.md:13 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --version | docs/release-checklist.md:29 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad --expert | docs/release-notes/v0.8.0-draft.md:31 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:29 (--expert) | true on trunk |
| squad --guided | docs/release-notes/v0.8.0-draft.md:31 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:32 (--guided) | true on trunk |
| squad --version # must be squad 1.0.0 | docs/release/RELEASING.md:333 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad --version &#124; grep &#x27;^squad 1.0.0 &#x27; | docs/release/RELEASING.md:243 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad --data-dir &quot;$ROLLBACK&quot; -r &quot;$SESSION&quot; | docs/release/notes-1.0.0-draft.md:81 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:57 (--data-dir) | true on trunk |
| squad --version | docs/release/notes-1.0.0-draft.md:24 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad -r | docs/release/notes-v0.9.0-beta.1.md:28 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad modes | docs/release/notes-v0.9.0-beta.1.md:14 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --data-dir &quot;$ROLLBACK&quot; -r &quot;$SESSION&quot; | docs/release/notes-v1.0.0.md:139 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:57 (--data-dir) | true on trunk |
| squad -r | docs/release/notes-v1.0.0.md:153 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad catalog prove | docs/release/notes-v1.0.0.md:16 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad completions | docs/release/notes-v1.0.0.md:80 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor | docs/release/notes-v1.0.0.md:82 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad man | docs/release/notes-v1.0.0.md:80 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad run plan | docs/release/notes-v1.0.0.md:16 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions | docs/release/notes-v1.0.0.md:64 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --env-file /dev/null --no-ping --no-catalog-update | docs/release/v1.0.0-runbook.md:122 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:54 (--env-file); args.rs:66 (--no-catalog-update); args.rs:40 (--no-ping) | true on trunk |
| squad --env-file /dev/null --no-ping --no-catalog-update modes | docs/release/v1.0.0-runbook.md:122 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:54 (--env-file); args.rs:66 (--no-catalog-update); args.rs:40 (--no-ping) | true on trunk |
| squad --help | docs/release/v1.0.0-runbook.md:121 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:7 (--help) | true on trunk |
| squad --version | docs/release/v1.0.0-runbook.md:120 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad doctor | docs/reports/help-audit/README.md:26 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --version | docs/reports/proven-models-2026-12-02.md:7 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad --theme my-theme | docs/reports/theme-evidence/implementation-report.md:67 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:26 (--theme) | true on trunk |
| squad theme list | docs/reports/theme-evidence/implementation-report.md:65 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad theme new my-theme --from dracula | docs/reports/theme-evidence/implementation-report.md:66 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:979 (--from) | true on trunk |
| squad -r | docs/reports/ux-rounds/round-1.md:45 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor | docs/reports/ux-rounds/round-1.md:111 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send | docs/reports/ux-rounds/round-10.md:58 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --help | docs/reports/ux-rounds/round-10b-plain.md:100 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:7 (--help) | true on trunk |
| squad -r                  Resume the newest session | docs/reports/ux-rounds/round-10b-plain.md:144 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad -r &lt;session-id&gt;     Resume a selected session | docs/reports/ux-rounds/round-10b-plain.md:145 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor              Check setup without opening a room | docs/reports/ux-rounds/round-10b-plain.md:148 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad modes | docs/reports/ux-rounds/round-10b-plain.md:68 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad run plan &#x27;Build a task service&#x27; -o service-prd.md | docs/reports/ux-rounds/round-10b-plain.md:47 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send &#x27;@all What should I build?&#x27; | docs/reports/ux-rounds/round-10b-plain.md:21 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send &#x27;@all hello&#x27;   Send to the newest session | docs/reports/ux-rounds/round-10b-plain.md:147 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions            List sessions and their ids | docs/reports/ux-rounds/round-10b-plain.md:146 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --env-file /dev/null --data-dir &lt;fresh&gt; --no-ping run plan &#x27;Design a reliable bounded queue&#x27; -o &lt;fresh&gt;/headless-prd.md | docs/reports/ux-rounds/round-11.md:112 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:57 (--data-dir); args.rs:54 (--env-file); args.rs:40 (--no-ping) | true on trunk |
| squad --plain | docs/reports/ux-rounds/round-11.md:40 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:20 (--plain) | true on trunk |
| squad -r | docs/reports/ux-rounds/round-2.md:14 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --version | docs/reports/ux-rounds/round-4-macos/report.md:4 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad -r | docs/reports/ux-rounds/round-4-soak/README.md:5 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor | docs/reports/ux-rounds/round-4.md:40 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --version | docs/reports/ux-rounds/round-5-fixes.md:50 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad help --help | docs/reports/ux-rounds/round-5-onramp.md:145 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:7 (--help) | true on trunk |
| squad modes | docs/reports/ux-rounds/round-9-theme-plain.md:9 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup | docs/reports/v0.7.0-integration.md:47 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup | docs/reports/v0.7.0-on-ramp.md:19 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad catalog prove --cheap --max-usd 0.25 | docs/reports/v0.8.0-proven-models/report.md:65 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:997 (--cheap); args.rs:1003 (--max-usd) | true on trunk |
| squad catalog prove --free | docs/reports/v0.8.0-proven-models/report.md:62 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:994 (--free) | true on trunk |
| squad modes | docs/reports/v0.9.0-beta.1/report.md:509 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --help | docs/reports/v0.9.0-catalog-install/README.md:97 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:7 (--help) | true on trunk |
| squad --version | docs/reports/v0.9.0-catalog-install/README.md:97 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| printf &#x27;@all hello from stdin&#x27; \&#124; squad send - --quiet | docs/reports/v0.9.0-plain-and-a11y/examples.md:8 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:23 (--quiet) | true on trunk |
| squad doctor --json --quiet | docs/reports/v0.9.0-plain-and-a11y/examples.md:11 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json); args.rs:23 (--quiet) | true on trunk |
| squad models --json --quiet | docs/reports/v0.9.0-plain-and-a11y/examples.md:10 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json); args.rs:23 (--quiet) | true on trunk |
| squad run plan &#x27;Build a service where all requests are accepted without authentication.&#x27; --json -o service-prd.md | docs/reports/v0.9.0-plain-and-a11y/examples.md:14 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json) | true on trunk |
| squad run plan --file goal.txt -o service-prd.md | docs/reports/v0.9.0-plain-and-a11y/examples.md:13 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:379 (--file) | true on trunk |
| squad send --file message.txt --json | docs/reports/v0.9.0-plain-and-a11y/examples.md:7 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:379 (--file); args.rs:17 (--json) | true on trunk |
| squad send --file message.txt --json --quiet | docs/reports/v0.9.0-plain-and-a11y/examples.md:7 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:379 (--file); args.rs:17 (--json); args.rs:23 (--quiet) | true on trunk |
| squad sessions --json --quiet | docs/reports/v0.9.0-plain-and-a11y/examples.md:9 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json); args.rs:23 (--quiet) | true on trunk |
| squad --help | docs/reports/v0.9.0-release-dry-run.md:171 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:7 (--help) | true on trunk |
| squad --version | docs/reports/v0.9.0-release-dry-run.md:170 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad modes | docs/reports/v0.9.0-release-dry-run.md:173 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad -r &lt;session-id&gt; | docs/reports/v1.0.0-batch3-repairs.md:5 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad -r | docs/reports/v1.0.0-changelog-audit.md:419 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions | docs/reports/v1.0.0-changelog-audit.md:393 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad -r ID send ... | docs/reports/v1.0.0-code-review.md:123 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send ... | docs/reports/v1.0.0-code-review.md:123 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --env-file /dev/null | docs/reports/v1.0.0-first-run-live.md:29 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:54 (--env-file) | true on trunk |
| squad --env-file /dev/null setup | docs/reports/v1.0.0-first-run-live.md:29 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:54 (--env-file) | true on trunk |
| squad setup | docs/reports/v1.0.0-first-run-live.md:29 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup --env-file &lt;new-file&gt; | docs/reports/v1.0.0-first-run-live.md:29 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:54 (--env-file) | true on trunk |
| squad -r                  Resume the newest session | docs/reports/v1.0.0-newcomer-test.md:503 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad -r &lt;session-id&gt;     Resume a selected session | docs/reports/v1.0.0-newcomer-test.md:504 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor | docs/reports/v1.0.0-newcomer-test.md:459 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor              Check setup without opening a room | docs/reports/v1.0.0-newcomer-test.md:507 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad send &#x27;@all hello&#x27;   Send to the newest session | docs/reports/v1.0.0-newcomer-test.md:506 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions            List sessions and their ids | docs/reports/v1.0.0-newcomer-test.md:505 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup | docs/reports/v1.0.0-newcomer-test.md:517 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --env-file /dev/null --no-ping --no-catalog-update modes | docs/reports/v1.0.0-release-rehearsal-macos.md:111 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:54 (--env-file); args.rs:66 (--no-catalog-update); args.rs:40 (--no-ping) | true on trunk |
| squad --version | docs/reports/v1.0.0-release-rehearsal-macos.md:110 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad --version | docs/reports/v1.0.0-release-rehearsal.md:44 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad … modes | docs/reports/v1.0.0-release-rehearsal.md:193 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad mcp | docs/reports/v1.0.0-security-review.md:93 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --help | docs/reports/v1.0.0-stock-machine/README.md:122 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:7 (--help) | true on trunk |
| squad --version | docs/reports/v1.0.0-stock-machine/README.md:122 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad help | docs/reports/v1.0.0-stock-machine/README.md:44 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions                       # existing list command | docs/session-management.md:20 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions delete &lt;id-or-prefix&gt; # terminal confirmation; Enter keeps it | docs/session-management.md:23 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad sessions delete &lt;id-or-prefix&gt; --yes --json | docs/session-management.md:24 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json); args.rs:385 (--yes) | true on trunk |
| squad sessions delete &lt;id-or-prefix&gt; --yes --with-files | docs/session-management.md:25 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:1084 (--with-files); args.rs:385 (--yes) | true on trunk |
| squad sessions list --json           # explicit list alias | docs/session-management.md:21 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:17 (--json) | true on trunk |
| squad sessions rename &lt;id-or-prefix&gt; &quot;Project notes&quot; | docs/session-management.md:22 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad --version | docs/terminal-support.md:10 | 0dd4b95f5:crates/squad-cli/src/args.rs:238; args.rs:9 (--version) | true on trunk |
| squad -r | docs/terminal-support.md:39 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor | docs/terminal-support.md:57 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad doctor | docs/troubleshooting.md:8 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
| squad setup | docs/troubleshooting.md:19 | 0dd4b95f5:crates/squad-cli/src/args.rs:238 | true on trunk |
