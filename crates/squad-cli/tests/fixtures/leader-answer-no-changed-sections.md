# Rulings

| ID | Verdict | Reason |
|---|---|---|
| A-D1 | ACCEPT | Real gap: `checkins` has no local-day column (`habit_tracker/storage.py:14-16`), so the F2 index cannot work without a migration. Added to F2 and §8 1.2. |
| A-D3 | MERGE into A-D5 | The non-dict body part is real and folded into the body contract. The narrow `IntegrityError` catch is already in F8's fix. |
| A-D4 | ACCEPT | Changing the token wire format needs an explicit rollout rule for existing `tokens` rows. Added to F14. |
| A-D5 | ACCEPT | Handlers assume a mapping (`habit_tracker/api/routes.py:9`, `:17`), and bodyless GETs have `body = None`. Merged with C-D3 into one F5 contract. |
| A-D6 | ACCEPT | The current tie-break is `(rank, name)` (`habit_tracker/leaderboard.py:44`), and the PRD fix does not preserve it. Added to F17 fix. |
| A-D7 | REJECT | Return-shape detail with little payoff; the PRD already says headers are returned from `call`. |
| A-D8 | REJECT | The pack shows no route or caller (`habit_tracker/api/app.py:15-20`). Deletion needs no product decision. |
| A-D9 | REJECT | Seed is LOW severity (F24) and the PRD already offers both options. |
| A-D10 | REJECT | A parameterized `LIKE` with `' or 1=1 --` returns `[]` deterministically in SQLite; the assertion is sound. |
| B-D1 + C-D1 | ACCEPT (merged) | Real WRONG: `Router.add` only substitutes `{name}` (`habit_tracker/api/router.py:17`), so writing `\d+` in the pattern drops the `id` group and `req.params["id"]` raises `KeyError`. F7 fix rewritten to accept `{id:\d+}`. |
| B-D2 | ACCEPT | Real WRONG: `tests/test_auth.py:23` does `token.split(".")`, which raises on a dot-free token. Added to F14 and §8 1.3. |
| B-D3 | ACCEPT | Real WRONG: `due_reminders` calls `list_habits` per user (`habit_tracker/reminders.py:15`), so the count is 1+1+U, not 3. DoD changed to U+2. |
| B-D4 + C-D2 | ACCEPT (merged) | Real WRONG: `routes.leaderboard` passes no `now` (`habit_tracker/api/routes.py:53`), and `build_leaderboard` never defaults it. F11 and §8 3.2 now normalize `now` first. |
| B-D5 | ACCEPT | Real CLARIFY: 5.2 allowed deletion while 4.4 required a revoked-token test. Decision fixed to keep revocation with a logout route. |
| B-D6 | ACCEPT | Real WRONG: `tests/test_api.py:41-47` already tests a 401 and a 404. F27 reworded to list the gaps. |
| B-D7 | ACCEPT | Real CLARIFY: 3.2 changes stale streaks, so "ranks equal pre-change output" is only true on a non-stale fixture. Stated. |
| B-D8 | ACCEPT | Real WRONG: `tests/test_reminders.py:3` imports `reminders.py`. Section 2 reworded to "no production importer". |
| B-D9 | ACCEPT | Real WRONG: `HTTP_X_API_KEY` becomes `X-Api-Key` via `.title()`, which is the conventional form. Example removed from F23. |
| C-D1 | MERGE into B-D1 | Same defect. |
| C-D2 | MERGE into B-D4 | Same defect. |
| C-D3 | MERGE into A-D5 | Real: a strict non-dict rule would reject bodyless GETs. F5 now rejects non-dict only when the raw body is non-empty. |
| C-D4 | ACCEPT | Real WRONG: a 400-day cap in F16 truncates longer streaks and contradicts F21. Cap removed. |

# 2. Architecture as it is

Single package `habit_tracker` plus `tests/` and `scripts/seed.py` (`pyproject.toml:8-12`, `scripts/seed.py:1-23`). No runtime dependencies (`pyproject.toml:6`).

| Path | Owns |
|---|---|
| `habit_tracker/models.py:5-25` | `User`, `Habit`, `Checkin` dataclasses |
| `habit_tracker/storage.py:23-104` | The only `sqlite3` user (`habit_tracker/storage.py:1`), schema at `:7-20`, all CRUD |
| `habit_tracker/streaks.py:4-37` | `local_day`, `checkin_days`, `current_streak`, `longest_streak` |
| `habit_tracker/leaderboard.py:6-45` | `week_start`, `_streak_for`, `build_leaderboard` |
| `habit_tracker/auth.py:9-44` | `issue_token`, `verify_token`, `revoke_token` |
| `habit_tracker/api/router.py:5-29` | `Request`, regex `Router`, `json_response` |
| `habit_tracker/api/routes.py:8-64` | Six handlers plus `authenticate` |
| `habit_tracker/api/app.py:12-41` | `build_app` WSGI closure, route table at `:15-20`, `main` at `:44-48` |
| `habit_tracker/reminders.py:4-18` | `due_reminders`, no route calls it |
| `habit_tracker/legacy_export.py:6-21` | CSV helpers, no caller |
| `habit_tracker/config.py:1-7` | Env-backed constants |

**Request flow.** `build_app` registers six routes (`habit_tracker/api/app.py:15-20`). For each request the closure matches the route, reads `CONTENT_LENGTH` and the body, builds `Request`, returns 404 for unknown routes, runs `routes.authenticate` when the route has `auth=True`, and calls the handler (`habit_tracker/api/app.py:22-39`). `authenticate` reads the bearer token and calls `verify_token`, which checks the signature, then the `tokens` row, then revocation and expiry (`habit_tracker/api/routes.py:56-64`, `habit_tracker/auth.py:25-40`).

**Boundaries.** `storage.py` is the only SQLite importer, as `docs/ARCHITECTURE.md:4` states. The HTTP boundary is not clean: parsing, header normalization, auth dispatch, and status formatting all sit in one closure (`habit_tracker/api/app.py:22-39`), so nothing between the wire and the handler can return a 400.

**Not wired.** `habit_tracker/reminders.py` has no production importer and no route. Only `tests/test_reminders.py:3` imports it. `habit_tracker/legacy_export.py` has no importer and no route.

# 3. Bugs

### F1. SQL injection in habit search
- Where: `habit_tracker/storage.py:65`
- Quote: `sql = f"select * from habits where user_id = {user_id} and name like '%{text}%'"`
- Problem: `text` comes from `GET /habits?q=` (`habit_tracker/api/routes.py:27-28`: `q = req.query.get("q")` and `habit_tracker/api/routes.py:28`). It is spliced into SQL with an f-string, then run unparameterized at `habit_tracker/storage.py:66`. Every other query in `storage.py` uses `?` (for example `habit_tracker/storage.py:38`). The route requires a token (`habit_tracker/api/app.py:17` has no `auth=False`), so the attacker is an authenticated user, and the injection reaches the `tokens` table, which holds live bearer tokens (`habit_tracker/storage.py:17-19`). **VERIFY** the exact payload by running it: a UNION must alias columns to `id`, `user_id`, `name`, `created_at` to survive `Habit(...)` construction at `habit_tracker/storage.py:67`.
- Severity: CRITICAL
- Fix: `rows = self.db.execute("select * from habits where user_id = ? and name like ? escape '\\'", (user_id, f"%{escaped}%")).fetchall()`, where `escaped` escapes `\`, `%`, and `_` in `text`. Add the `escape '\\'` clause so the LIKE escaping works.
- Payoff: closes the injection path and removes the only f-string SQL in the pack.

### F2. Check-ins are not limited to one per habit per local day
- Where: `habit_tracker/api/routes.py:36`
- Quote: `checkin = ctx.store.add_checkin(habit.id, req.user_id)`
- Problem: `add_checkin` inserts unconditionally (`habit_tracker/storage.py:69-76`), and the schema has no uniqueness on `(habit_id, day)` (`habit_tracker/storage.py:14-16`). The leaderboard counts raw rows (`habit_tracker/leaderboard.py:34`: `"checkins": len(this_week),`), so repeated POSTs inflate rank. Streaks are safe because days are a set (`habit_tracker/streaks.py:10`).
- Missing: the rule "check in once per day per habit" (`README.md:8`) has no guard in `check_in` (`habit_tracker/api/routes.py:32-37`) or `add_checkin`.
- Severity: HIGH
- Fix: (1) Migration: add a `local_day text not null` column to `checkins`, backfill it from `at` using each user's `tz_offset_minutes`, and add `local_day` to the `Checkin` dataclass (`habit_tracker/models.py:20-25`). Every writer sets it at insert time. (2) Add a unique index on `(habit_id, local_day)`. (3) In `check_in`, use `INSERT ... ON CONFLICT DO NOTHING`, and return 409 when no row is inserted. The unique index also makes the rule hold under concurrency.
- Payoff: truthful leaderboard counts; one endpoint stops being an amplification vector.

### F3. Documented rate limit and Retry-After do not exist
- Where: `README.md:12`
- Quote: `- Rate limited: every token is limited to 100 requests per minute, and extra`
- Missing: a counter, a window, a 429 response, or a `Retry-After` header in `habit_tracker/api/app.py`, `habit_tracker/api/routes.py`, `habit_tracker/config.py:1-7`, or `habit_tracker/storage.py:7-20`. `README.md:13` also promises `requests get a 429 with a Retry-After header`.
- Problem: an authenticated client can call any route at unlimited rate. A leaked token is an unbounded write channel into `POST /habits/{id}/checkins`.
- Severity: HIGH
- Fix: either implement it or delete `README.md:12-13`. To implement: add `RATE_LIMIT_PER_MINUTE = 100` and `RATE_WINDOW_SECONDS = 60` to `habit_tracker/config.py`, a counter table to `habit_tracker/storage.py:7-20`, and a `check_rate` call in `routes.authenticate` after `verify_token` (`habit_tracker/api/routes.py:61`). Return 429 with `Retry-After` when exceeded.
- Payoff: README becomes true; per-token write volume is bounded at 100/min.

### F4. "Token auth for every write" is contradicted by an unauthenticated write route
- Where: `habit_tracker/api/app.py:15`
- Quote: `router.add("POST", "/users", routes.create_user, auth=False)`
- Missing: `README.md:11` promises `- Token auth for every write`. `POST /users` creates a row and is unauthenticated.
- Problem: anyone can create users without limit (no rate limit, F3). This is probably intended for sign-up, but the README does not say so.
- Severity: LOW
- Fix: either document open sign-up in `README.md` or gate `POST /users` behind a shared invite secret. Pick one and make README match.
- Payoff: documentation matches behaviour; removes an unbounded anonymous write.

### F5. Malformed JSON, bad Content-Length, and non-object bodies raise unhandled exceptions
- Where: `habit_tracker/api/app.py:30`
- Quote: `headers, json.loads(raw) if raw else None,`
- Problem: `json.loads` on `{oops` raises `JSONDecodeError` here, outside any try block. `int(environ.get("CONTENT_LENGTH") or 0)` at `habit_tracker/api/app.py:24` raises `ValueError` on a non-numeric length. A JSON array body passes through, then `.get` fails on a list at `habit_tracker/api/routes.py:9` and `habit_tracker/api/routes.py:17`. Each becomes a server error.
- Severity: HIGH
- Fix: extract `parse_request(environ)`. It returns `json_response(400, {"error": "invalid body"})` for a bad length, bad JSON, or a non-dict body when the raw body is non-empty. An empty body yields `body = None`, which handlers already tolerate through `(req.body or {})`. Handlers keep that guard. Also wrap dispatch in a catch-all that returns a JSON 500 without a traceback.
- Payoff: removes three exception classes from the request path; bodyless GETs keep working.

### F6. Request body read is unbounded
- Where: `habit_tracker/api/app.py:25`
- Quote: `raw = environ["wsgi.input"].read(length) if length else b""`
- Problem: `length` comes straight from `CONTENT_LENGTH` (`habit_tracker/api/app.py:24`) with no cap. A client can declare and send a very large body, and the whole body is read into memory before JSON parsing.
- Severity: MEDIUM
- Fix: reject `length > 65536` with 413 before reading. Parse the header in the same `parse_request` helper as F5.
- Payoff: bounds per-request memory to a fixed cap.

### F7. Non-integer habit id raises ValueError
- Where: `habit_tracker/api/routes.py:33`
- Quote: `habit = ctx.store.get_habit(int(req.params["id"]))`
- Problem: the route regex matches any non-slash text (`habit_tracker/api/router.py:17`: `regex = re.compile("^" + re.sub(r"\{(\w+)\}", r"(?P<\1>[^/]+)", pattern) + "$")`). `GET /habits/abc/streak` reaches `int("abc")` at `habit_tracker/api/routes.py:41` and raises the same way.
- Severity: MEDIUM
- Fix: extend `Router.add` in `habit_tracker/api/router.py:17` so a placeholder may carry a pattern. Use `re.sub(r"\{(\w+)(?::([^}]+))?\}", lambda m: f"(?P<{m[1]}>{m[2] or '[^/]+'})", pattern)`. Then write `{id:\d+}` in `habit_tracker/api/app.py:18-19`. The `id` group is kept, so `req.params["id"]` still exists, and bad ids fall to 404. Do not remove `{id}` from the patterns.
- Payoff: two handlers hardened in one edit; removes a 500 path.

### F8. Invalid tz offset and duplicate user name raise 500
- Where: `habit_tracker/api/routes.py:12`
- Quote: `user = ctx.store.add_user(name, int(req.body.get("tz_offset_minutes", 0)))`
- Problem: `int("west")` raises `ValueError`. Any integer is accepted, including huge values, which feed `timedelta` arithmetic in `habit_tracker/streaks.py:6` (**VERIFY** overflow). A duplicate name violates `name text not null unique` (`habit_tracker/storage.py:9`) and raises `sqlite3.IntegrityError` in `add_user` (`habit_tracker/storage.py:30-33`). Both become 500s.
- Severity: MEDIUM
- Fix: validate `tz_offset_minutes` as an int in `[-840, 840]` and return 400 otherwise. Wrap only the `add_user` insert in `try/except sqlite3.IntegrityError` and return 409 `{"error": "name taken"}`. Other database errors stay 500. Note that 409 on name reveals which names exist; see F4.
- Payoff: two 500 classes become 4xx responses with clear messages.

### F9. Reason phrase is always "OK"
- Where: `habit_tracker/api/app.py:38`
- Quote: `start_response(f"{status} OK", hdrs)`
- Problem: a 401 is sent as `401 OK` and a 404 as `404 OK`. Clients and logs that read the reason phrase get the wrong text. Tests cannot see it (`tests/test_api.py:20`).
- Severity: LOW
- Fix: `start_response(f"{status} {HTTPStatus(status).phrase}", hdrs)` with `from http import HTTPStatus`.
- Payoff: correct status lines for all six routes; one line.

### F10. current_streak compares local days with a UTC today
- Where: `habit_tracker/streaks.py:18`
- Quote: `today = today or datetime.now(timezone.utc).date()`
- Problem: `days` are local dates (`habit_tracker/streaks.py:6`, `:10`), but the staleness test at `habit_tracker/streaks.py:19` compares them to the UTC date. For a user at -600 minutes at 03:00 UTC, the local day is still yesterday, so the streak can be reported one day off. The route passes only the offset (`habit_tracker/api/routes.py:47`), so the caller cannot fix it.
- Severity: MEDIUM
- Fix: `today = today or local_day(datetime.now(timezone.utc), tz_offset_minutes)`.
- Payoff: correct streaks at day boundaries for every non-UTC user.

### F11. Leaderboard streak ignores whether the streak is still live
- Where: `habit_tracker/leaderboard.py:30`
- Quote: `days = sorted({(c.at + timedelta(minutes=user.tz_offset_minutes)).date() for c in checkins})`
- Problem: `checkins` is the full history (`habit_tracker/leaderboard.py:28`), and `_streak_for` (`habit_tracker/leaderboard.py:12-21`) returns the run ending at the last day with no freshness check. A user who stopped three weeks ago keeps a `"streak"` value. `current_streak` returns 0 for the same data (`habit_tracker/streaks.py:19-20`). The two numbers disagree for the same input.
- Severity: MEDIUM
- Fix: at the top of `build_leaderboard` (`habit_tracker/leaderboard.py:25`), add `now = now or datetime.now(timezone.utc)`. The route calls it with no `now` (`habit_tracker/api/routes.py:53`). Then pass `today=local_day(now, user.tz_offset_minutes)` into the streak function (see F21) so stale runs return 0.
- Payoff: one input, one answer; ranking can no longer be kept by abandoning a streak.

### F12. Signature compared with !=
- Where: `habit_tracker/auth.py:31`
- Quote: `if _sign(raw) != sig:`
- Problem: string comparison of an HMAC is not constant time. `hmac` is already imported (`habit_tracker/auth.py:2`) and `compare_digest` is unused.
- Severity: LOW
- Fix: `if not hmac.compare_digest(_sign(raw), sig):`.
- Payoff: one line; removes the only timing-sensitive comparison. Largely moot if F14 removes the signature.

### F13. Default signing secret is a published constant
- Where: `habit_tracker/config.py:4`
- Quote: `TOKEN_SECRET = os.environ.get("HABIT_SECRET", "dev-secret-change-me")`
- Problem: if `HABIT_SECRET` is unset, the constant is used. The README run instructions do not set it (`README.md:16-18`). **Correction to the source reviews:** forging a token also needs a matching `tokens` row (`habit_tracker/auth.py:33-35`), so the secret alone does not grant access. Severity is therefore MEDIUM, not HIGH. **VERIFY** whether any deployment sets `HABIT_SECRET`; the pack does not show deployment config.
- Severity: MEDIUM
- Fix: raise at startup when `HABIT_SECRET` is unset outside tests. Or remove the signature entirely (F14).
- Payoff: no silent default in production.

### F14. Token design: 64-bit, plaintext at rest, signature adds nothing
- Where: `habit_tracker/auth.py:19`
- Quote: `raw = secrets.token_hex(8)`
- Problem: three issues. (a) 8 random bytes is 64 bits. (b) `verify_token` needs an exact `tokens.token` row (`habit_tracker/auth.py:33-35`), so the HMAC (`habit_tracker/auth.py:13-14`) never admits a token the database would reject. It only adds the F12 comparison and a secret to manage. (c) Tokens are stored in plaintext (`habit_tracker/storage.py:18`: `token text primary key, user_id integer not null, issued_at integer not null, revoked integer not null default 0`), so a copy of `habits.db` yields live bearer tokens.
- Severity: MEDIUM
- Fix: issue `secrets.token_urlsafe(32)`, store `sha256(token)` in a `token_hash` column, look up by hash, and drop `_sign`, `TOKEN_SECRET`, and the `.`-split format. Rollout: new tokens use the hash format. Existing `tokens` rows stay verifiable on the old path until `issued_at + TOKEN_TTL_SECONDS` (`habit_tracker/config.py:5`) has passed, then the old path and rows are deleted. Rewrite `tests/test_auth.py:21-25` (`test_bad_signature`) for the new format, because it splits on `"."` at `tests/test_auth.py:23`.
- Payoff: about 14 lines removed; 256-bit tokens; a database leak no longer yields usable credentials after one TTL.

### F15. Token revocation has no caller
- Where: `habit_tracker/auth.py:43`
- Quote: `def revoke_token(store, token):`
- Problem: `revoke_token` and `Store.revoke_token` (`habit_tracker/storage.py:102-104`) are never called. No route logs out (`habit_tracker/api/app.py:15-20`). The read path is live (`habit_tracker/auth.py:36-37`: `if row["revoked"]:`), so the column can only be set by hand.
- Severity: LOW
- Fix: add `POST /auth/logout` with `auth=True` calling `revoke_token`. Revocation is kept as a decision; see §8 5.2.
- Payoff: no half-built feature.

# 5. Performance and speed

### F16. Leaderboard issues one full-history query per user
- Where: `habit_tracker/leaderboard.py:28`
- Quote: `checkins = store.list_checkins(user_id=user.id)`
- Problem: U users give U queries, and each returns every check-in ever recorded for that user (`habit_tracker/storage.py:78-90` has no time bound). Python then filters for the week (`habit_tracker/leaderboard.py:29`) and builds the day set (`habit_tracker/leaderboard.py:30`). Cost tracks total history, not team size.
- Severity: MEDIUM
- Fix: one query, `select user_id, at from checkins order by user_id, at`, grouped in Python for both the weekly count and the day set. Do not cap the history at a day count, because a cap truncates long streaks and disagrees with `current_streak` (`habit_tracker/streaks.py:13-26`).
- Payoff: query count goes from U to 1. Memory still scales with total history, but nothing is silently truncated.

### F17. Rank computation is quadratic in users
- Where: `habit_tracker/leaderboard.py:38`
- Quote: `for row in rows:`
- Problem: the nested loop at `habit_tracker/leaderboard.py:38-42` compares every row to every other row. Quadratic in user count. Small at team scale.
- Severity: LOW
- Fix: sort once by `(checkins, streak)` descending, then assign ranks in one pass, giving tied rows the same rank. Keep the current deterministic tie-break on `name` (`habit_tracker/leaderboard.py:44`: `ranked.sort(key=lambda r: (r["rank"], r["name"]))`). State the sort keys explicitly in the code.
- Payoff: O(U²) → O(U log U); same output.

### F18. reminders.py issues two queries per user
- Where: `habit_tracker/reminders.py:12`
- Quote: `for c in store.list_checkins(user_id=user.id)`
- Problem: `habit_tracker/reminders.py:8` loads users, then `habit_tracker/reminders.py:12` loads check-ins per user, then `habit_tracker/reminders.py:15` loads habits per user. Total is 1 + 2U queries. The reminders module has no route (see F22 and §2), so impact is small.
- Severity: LOW
- Fix: fetch check-ins once with `store.list_checkins()` and group by `user_id` in Python. Keep the per-user `store.list_habits` call. Revisit when a reminders route exists.
- Payoff: query count from 2U+1 to U+2 (one users query, one check-ins query, U habit lists).

### F19. Habit-limit check loads every habit row to count them
- Where: `habit_tracker/api/routes.py:20`
- Quote: `if len(ctx.store.list_habits(req.user_id)) >= MAX_HABITS_PER_USER:`
- Problem: `list_habits` builds dataclasses (`habit_tracker/storage.py:60-62`) only for `len()`. The limit is 25 (`habit_tracker/config.py:7`), so cost is small. The check and the insert at `habit_tracker/api/routes.py:22` are separate statements, so two concurrent creates can exceed the limit (**VERIFY** under a threaded server; `main()` uses `make_server` at `habit_tracker/api/app.py:48`).
- Severity: LOW
- Fix: add `count_habits(user_id)` using `select count(*) from habits where user_id = ?`.
- Payoff: no row construction on create; clearer dependency.

### F20. No indexes on checkins or habits
- Where: `habit_tracker/storage.py:14`
- Quote: `create table if not exists checkins (`
- Problem: `list_checkins` filters on `habit_id` or `user_id` (`habit_tracker/storage.py:78-90`), and `list_habits` filters on `user_id` (`habit_tracker/storage.py:61`). No index is declared in `SCHEMA` (`habit_tracker/storage.py:7-20`).
- Severity: LOW
- Fix: add `create index if not exists idx_checkins_habit on checkins(habit_id, at);`, `create index if not exists idx_checkins_user on checkins(user_id);`, and `create index if not exists idx_habits_user on habits(user_id);` to `SCHEMA`.
- Payoff: scans become index seeks as data grows; no code change.

# 6. Maintainability and architecture

### F21. Two streak implementations that can diverge
- Where: `habit_tracker/leaderboard.py:12`
- Quote: `def _streak_for(days):`
- Problem: `_streak_for` (`habit_tracker/leaderboard.py:12-21`) and `current_streak` (`habit_tracker/streaks.py:13-26`) both compute consecutive-day runs. They already disagree on freshness (F11). Any rule change must be made twice.
- Severity: LOW
- Fix: delete `_streak_for`. In `build_leaderboard`, normalize `now` first (see F11), then call `current_streak(checkins, user.tz_offset_minutes, today=local_day(now, user.tz_offset_minutes))`.
- Payoff: about 10 lines removed; F11 fixed by construction.

### F22. legacy_export.py is dead code
- Where: `habit_tracker/legacy_export.py:6`
- Quote: `def export_checkins_csv(store):`
- Problem: neither exporter is imported (`export_users_csv` is at `habit_tracker/legacy_export.py:15`), no route calls them (`habit_tracker/api/app.py:15-20`), and `README.md:22-31` lists no export endpoint. No test covers them.
- Severity: LOW
- Fix: delete `habit_tracker/legacy_export.py`.
- Payoff: 21 lines and two untested public functions removed.

### F23. WSGI closure mixes transport with dispatch
- Where: `habit_tracker/api/app.py:24`
- Quote: `length = int(environ.get("CONTENT_LENGTH") or 0)`
- Problem: one closure (`habit_tracker/api/app.py:22-39`) parses length, decodes JSON, normalizes headers (`habit_tracker/api/app.py:26`), builds `Request`, attaches params, decides 404, runs auth, and formats the status. Only a full fake `environ` reaches it (`tests/test_api.py:10-20`), so header and status logic cannot be unit-tested. The header rewrite at `habit_tracker/api/app.py:26` is a case normalization; only `Authorization` is read (`habit_tracker/api/routes.py:57`), so nothing else depends on it.
- Severity: LOW
- Fix: extract `parse_request(environ)` and `send(status, payload, start_response)` into `habit_tracker/api/router.py`. Unit-test `parse_request` on malformed input (F5, F6).
- Payoff: these behaviours become testable without a WSGI fixture.

### F24. seed.py fails on re-run
- Where: `scripts/seed.py:14`
- Quote: `user = store.add_user(name, tz_offset_minutes=(i - 3) * 60)`
- Problem: user names are unique (`habit_tracker/storage.py:9`). A second run inserts the same names and raises `sqlite3.IntegrityError`. Seeding also uses the default `habits.db` path (`habit_tracker/config.py:3`).
- Severity: LOW
- Fix: skip existing names, or accept a `HABIT_DB` override and document it.
- Payoff: repeatable demo setup.

# 7. Test gaps

### F25. Tautological leaderboard test
- Where: `tests/test_leaderboard.py:26`
- Quote: `self.assertEqual(board, board)`
- Problem: compares a value to itself. It passes for any ranking, including none, so it verifies nothing.
- Severity: MEDIUM
- Fix: assert `board[0]["rank"] == 1`, that equal `(checkins, streak)` pairs share a rank, and a stale-streak case for F11 (last check-in ten days before `now` gives `"streak": 0`).
- Payoff: converts one dead assertion into a ranking-contract test.

### F26. API test helper discards headers and reason phrase
- Where: `tests/test_api.py:19`
- Quote: `chunks = app(environ, lambda status, headers: out.update(status=status))`
- Problem: `headers` is never stored. `tests/test_api.py:20` keeps only the number. So F9 is invisible, and no header such as `Retry-After` (F3) could be asserted.
- Severity: MEDIUM
- Fix: store headers in `out` and return them from `call`. Assert `Content-Type: application/json` and the full status line.
- Payoff: header and status coverage for all routes through one helper change.

### F27. Error branches are untested
- Where: `habit_tracker/api/routes.py:11`
- Quote: `return json_response(400, {"error": "name is required"})`
- Problem: the only 400 test for this handler is `tests/test_api.py:29-31`. Two other error paths are covered: a 401 on `GET /habits` without a token (`tests/test_api.py:41-43`) and a 404 on an unknown route (`tests/test_api.py:45-47`). Untested: the 409 habit limit (`habit_tracker/api/routes.py:21`), 404 on both habit routes (`habit_tracker/api/routes.py:35`, `habit_tracker/api/routes.py:43`), cross-user access (`habit_tracker/api/routes.py:34`, `habit_tracker/api/routes.py:42`), malformed JSON (F5), bad id (F7), duplicate name (F8), duplicate check-in (F2). The ownership check is the most security-relevant branch and has no test.
- Severity: HIGH
- Fix: add `tests/test_api_errors.py` with one test per branch: habit-limit 409 after `MAX_HABITS_PER_USER + 1` creates, cross-user 404, malformed body 400, `/habits/abc/streak` 404, duplicate name 409, duplicate check-in 409, missing header 401, `Authorization: Basic x` 401.
- Payoff: about 10 error returns covered; the ownership check is locked down.

### F28. Auth expiry and revocation are never tested
- Where: `habit_tracker/auth.py:38`
- Quote: `if now - row["issued_at"] > TOKEN_TTL_SECONDS:`
- Problem: `tests/test_auth.py:13-25` covers valid, malformed, and bad-signature tokens only. The revoked branch (`habit_tracker/auth.py:36-37`) and the expiry branch (`habit_tracker/auth.py:38-39`) are untested. `verify_token` already takes `now` (`habit_tracker/auth.py:25`), so both are easy to test deterministically.
- Severity: MEDIUM
- Fix: `test_expired` with `now = issued + TOKEN_TTL_SECONDS + 1` expecting `AuthError`; `test_revoked` that calls `revoke_token` then expects `AuthError`.
- Payoff: both security branches covered in about 8 lines.

### F29. No timezone or injection unit coverage
- Where: `tests/test_streaks.py:14`
- Quote: `class StreakTests(unittest.TestCase):`
- Problem: none of the five streak tests (`tests/test_streaks.py:15-32`) passes `tz_offset_minutes`, although that parameter drives `local_day` (`habit_tracker/streaks.py:6`). `tests/test_storage.py:27-32` searches only `"run"`, so the injection at `habit_tracker/storage.py:65` is untested. `tests/test_reminders.py` never uses a non-zero offset, although `due_reminders` computes a local day (`habit_tracker/reminders.py:9`).
- Severity: HIGH
- Fix: (a) `search_habits(u.id, "' or 1=1 --")` returns `[]` and never returns another user's habit; `search_habits(u.id, "%")` does not match everything. (b) a `tz_offset_minutes=-600` streak case around midnight (covers F10). (c) a `tz_offset_minutes=720` reminder case around midnight.
- Payoff: regression tests for F1 and F10.

### F30. Write routes lack unauthorized-request tests
- Where: `habit_tracker/api/routes.py:16`
- Quote: `def create_habit(ctx, req):`
- Problem: `tests/test_api.py:41-43` checks only `GET /habits` without a token. `POST /habits` and `POST /habits/{id}/checkins` have no 401 test.
- Severity: MEDIUM
- Fix: parametrized tests for both write routes with no token and with a malformed token.
- Payoff: locks down the most sensitive routes.

# 8. Fix plan

Ranked by value. Each line item lists the findings it fixes and a DONE block.

## Phase 1: Security and data integrity

**1.1 Parameterize habit search and escape LIKE wildcards.** Fixes F1. Payoff: closes the CRITICAL injection and the full-database read.
- Change: `habit_tracker/storage.py:64-67`; add an escape helper.
- DONE: `grep -n "f\"select" habit_tracker/storage.py` prints nothing; the adversarial tests from 4.3 pass; `search_habits` uses only `?` placeholders.

**1.2 Enforce one check-in per habit per local day.** Fixes F2. Payoff: truthful leaderboard; no duplicate-day inflation.
- Change: `habit_tracker/storage.py:7-20` (add `local_day` column with backfill, and unique index), `habit_tracker/models.py:20-25`, `habit_tracker/api/routes.py:32-37`, `habit_tracker/storage.py:69-76`.
- DONE: a second same-local-day POST returns 409; the stored count for that day is 1; `build_leaderboard` reports `"checkins": 1` for that user; the unique index appears in `.schema`.

**1.3 Remove the token secret default and redesign tokens.** Fixes F13, F14, F12. Payoff: about 14 lines removed; 256-bit tokens; database leak no longer yields usable tokens after one TTL.
- Change: `habit_tracker/config.py:4`, `habit_tracker/auth.py:13-22,31`, `habit_tracker/storage.py:17-19` (add `token_hash`), and `tests/test_auth.py:21-25` (rewrite `test_bad_signature` for the new format).
- DONE: `grep -rn "TOKEN_SECRET\|_sign" habit_tracker/` prints nothing; `tests/test_auth.py` and `tests/test_api.py` pass with tokens from `POST /users`.

**1.4 Implement the documented rate limit or delete the claim.** Fixes F3. Payoff: README becomes true; per-token write volume bounded.
- Change: `habit_tracker/config.py:1-7`, `habit_tracker/storage.py:7-20`, `habit_tracker/api/routes.py:56-64`. Alternative: delete `README.md:12-13`.
- DONE: 101 requests with one token return 429 with `Retry-After` on the 101st; requests 1-100 do not; a second token is unaffected. Or `README.md:12-13` is removed and grep confirms no `429` text remains in `README.md`.

## Phase 2: Correct HTTP behaviour

**2.1 Fail closed on unparseable requests and cap body size.** Fixes F5, F6. Payoff: three exception classes removed; memory bounded.
- Change: `habit_tracker/api/app.py:22-39` (extract `parse_request`, see 4.2); catch-all around dispatch. Non-empty non-dict bodies are rejected; empty bodies pass as `None`.
- DONE: tests POST `{oops`, a non-empty JSON array, and `CONTENT_LENGTH=abc`, each returning 400; a bodyless `GET /habits` still returns 200 with a token; a 70 KB body returns 413; no test output contains `Traceback`.

**2.2 Reject non-numeric ids.** Fixes F7. Payoff: two handlers hardened in one edit; `id` group kept.
- Change: `habit_tracker/api/router.py:17` (placeholder pattern support), then `habit_tracker/api/app.py:18-19` use `{id:\d+}`.
- DONE: `GET /habits/abc/streak` and `POST /habits/abc/checkins` return 404 in tests; `GET /habits/1/streak` still returns 200 for an owned habit.

**2.3 Validate tz offset and map duplicate names to 409.** Fixes F8. Payoff: 500 paths become 4xx.
- Change: `habit_tracker/api/routes.py:12`, `habit_tracker/api/routes.py:17` (non-dict guard).
- DONE: `tz_offset_minutes: "west"` returns 400; `tz_offset_minutes: 10**9` returns 400; duplicate `POST /users` returns 409.

**2.4 Correct the reason phrase.** Fixes F9. Payoff: correct status lines.
- Change: `habit_tracker/api/app.py:38`.
- DONE: a 401 response's status line is `401 Unauthorized`.

**2.5 Decide open sign-up.** Fixes F4. Payoff: README matches behaviour.
- Change: `README.md:11` or `habit_tracker/api/app.py:15`.
- DONE: either README states that `POST /users` is open, or `POST /users` requires a shared secret and a test proves it.

## Phase 3: Streak and leaderboard correctness

**3.1 Use the user's local today in current_streak.** Fixes F10. Payoff: correct streaks at day boundaries.
- Change: `habit_tracker/streaks.py:18`.
- DONE: a test with `tz_offset_minutes=-600` at a UTC time whose local day is yesterday asserts the expected streak; the five existing streak tests pass unchanged.

**3.2 Collapse streak logic and drop stale streaks from the leaderboard.** Fixes F11, F21. Payoff: about 10 lines removed; one source of truth.
- Change: at the top of `build_leaderboard` (`habit_tracker/leaderboard.py:25`) add `now = now or datetime.now(timezone.utc)`. Delete `habit_tracker/leaderboard.py:12-21`. Call `current_streak` with `today=local_day(now, user.tz_offset_minutes)` at `habit_tracker/leaderboard.py:35`.
- DONE: `GET /leaderboard` works with no `now` argument; a user whose last check-in is ten days before `now` shows `"streak": 0`; `grep -n "_streak_for" habit_tracker/leaderboard.py` prints nothing.

**3.3 Leaderboard query shape.** Fixes F16, F17. Payoff: query count from U to 1; rank step from quadratic to sort.
- Change: `habit_tracker/leaderboard.py:27-44`. One unbounded check-in query, no day cap.
- DONE: with three users and many check-ins, a counting wrapper on `Store.db.execute` shows at most 1 check-in query; ranks equal the output of 3.2 on the same fixture (a fixture without stale streaks, or with the 3.2 rule applied); rank assignment has one sort pass.

## Phase 4: Test coverage

**4.1 Replace the tautological test.** Fixes F25. Payoff: one dead assertion becomes a contract test.
- Change: `tests/test_leaderboard.py:24-26`.
- DONE: `grep -n "assertEqual(board, board)" tests/test_leaderboard.py` prints nothing; the new test fails if every rank is set to 1.

**4.2 Make the API test helper expose headers; extract parse_request.** Fixes F26, F23. Payoff: header assertions possible; parsing unit-testable.
- Change: `tests/test_api.py:19-20`; `habit_tracker/api/app.py:22-39` to `habit_tracker/api/router.py`.
- DONE: `call` returns headers; a test asserts `Content-Type: application/json`; `parse_request` has direct unit tests; `wc -l habit_tracker/api/app.py` is at most 35.

**4.3 Add error-branch and injection tests.** Fixes F27, F29, F30, F2 (test side), F1 (test side). Payoff: about 10 error branches covered, including the ownership check.
- Change: new `tests/test_api_errors.py`; additions to `tests/test_storage.py` and `tests/test_streaks.py`; `tests/test_reminders.py` non-zero offset case.
- DONE: `tests/test_api_errors.py` has at least 8 test methods; the injection test fails if `habit_tracker/storage.py:65` is restored to the f-string; `tests/test_streaks.py` contains `tz_offset_minutes`.

**4.4 Cover token expiry and revocation.** Fixes F28. Payoff: both security branches covered.
- Change: `tests/test_auth.py` (`test_expired`, `test_revoked`).
- DONE: both tests exist and pass; `grep -c "expired\|revoked" tests/test_auth.py` is at least 2.

## Phase 5: Deletions and cleanup

**5.1 Delete legacy_export.py.** Fixes F22. Payoff: 21 lines removed.
- Change: `habit_tracker/legacy_export.py`.
- DONE: file absent; `grep -rn "legacy_export" .` prints nothing; the suite passes.

**5.2 Keep revocation and add logout.** Fixes F15. Payoff: revocation has a caller and a test (no deletion path).
- Change: add `POST /auth/logout` (`auth=True`) in `habit_tracker/api/app.py:15-20` calling `revoke_token`.
- DONE: a logout test shows the revoked token gets 401 on the next request; `grep -rn "revoke_token" habit_tracker/` shows a caller in `routes.py`.

**5.3 Seed script re-run and habit-limit count.** Fixes F24, F19. Payoff: repeatable demo; no row construction for the limit check.
- Change: `scripts/seed.py:14`; `habit_tracker/api/routes.py:20` with a new `count_habits`.
- DONE: `python scripts/seed.py` run twice exits 0; the limit test in 4.3 still passes.

## Phase 6: Schema

**6.1 Add the indexes.** Fixes F20. Payoff: scans become index seeks.
- Change: `habit_tracker/storage.py:7-20`.
- DONE: `sqlite3 habits.db ".schema"` lists the three indexes; `EXPLAIN QUERY PLAN` for the streak query reports an index.

**6.2 reminders.py query count.** Fixes F18. Payoff: query count from 2U+1 to U+2.
- Change: `habit_tracker/reminders.py:8-15`.
- DONE: a counting wrapper shows exactly U+2 queries for three users (5 queries): one users query, one check-ins query, three habit queries.

# 9. Definition of done

| Phase / item | Checkable criterion |
|---|---|
| 1.1 | `grep -n 'f"select' habit_tracker/storage.py` prints nothing; the injection tests in 4.3 pass. |
| 1.2 | Second same-day POST returns 409; the stored count for that day is 1; the unique index appears in `.schema`; `checkins` has a `local_day` column. |
| 1.3 | `grep -rn "TOKEN_SECRET\|_sign" habit_tracker/` prints nothing; token tests pass, including the rewritten `test_bad_signature`. |
| 1.4 | Request 101 with one token returns 429 with `Retry-After`; requests 1-100 do not; a second token is unaffected. Or `README.md:12-13` is removed. |
| 2.1 | Malformed JSON, non-empty JSON array, and `CONTENT_LENGTH=abc` each return 400; a bodyless `GET /habits` returns 200; 70 KB body returns 413; no `Traceback` in test output. |
| 2.2 | `/habits/abc/streak` and `/habits/abc/checkins` return 404; `/habits/1/streak` for an owned habit returns 200. |
| 2.3 | `tz_offset_minutes: "west"` returns 400; duplicate `POST /users` returns 409. |
| 2.4 | 401 response status line reads `401 Unauthorized`. |
| 2.5 | README states open sign-up, or `POST /users` requires the shared secret and a test proves it. |
| 3.1 | A `-600` offset streak test around midnight passes; the five existing streak tests pass unchanged. |
| 3.2 | `GET /leaderboard` works without a `now` argument; user with last check-in ten days old shows `"streak": 0`; `grep -n "_streak_for" habit_tracker/leaderboard.py` prints nothing. |
| 3.3 | Counting wrapper shows at most 1 check-in query for the leaderboard; ranks match the 3.2 output on the same fixture. |
| 4.1 | `grep -n "assertEqual(board, board)" tests/test_leaderboard.py` prints nothing; the new test fails if all ranks are 1. |
| 4.2 | `call` returns headers; `parse_request` has direct tests; `wc -l habit_tracker/api/app.py` is at most 35. |
| 4.3 | `tests/test_api_errors.py` has at least 8 methods; the injection test fails on revert of 1.1; `tests/test_streaks.py` uses `tz_offset_minutes`. |
| 4.4 | Expired and revoked token tests exist and pass. |
| 5.1 | `habit_tracker/legacy_export.py` does not exist; `grep -rn "legacy_export" .` prints nothing. |
| 5.2 | A logout test shows a revoked token gets 401; revocation has a caller in `habit_tracker/api/routes.py` or `habit_tracker/api/app.py`. |
| 5.3 | `python scripts/seed.py` run twice exits 0; the habit-limit test passes. |
| 6.1 | `.schema` lists the three indexes; `EXPLAIN QUERY PLAN` reports an index for the streak query. |
| 6.2 | Counting wrapper shows exactly U+2 queries for three users in reminders (5 total). |
| Whole release | `python -m unittest discover` reports 0 failures; the test count is at least 21 existing plus the new ones; every README claim in `README.md:8`, `README.md:11`, and `README.md:12-13` is implemented and tested, or corrected in the README. |
