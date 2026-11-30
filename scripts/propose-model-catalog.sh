#!/usr/bin/env bash
# CI-only PR writer. Never writes the default branch; repeated runs reuse the PR slot.
set -euo pipefail
branch=automation/model-catalog
if [[ "$branch" == "${DEFAULT_BRANCH:?default branch required}" ]]; then
    printf 'Refusing to update the default branch.\n' >&2
    exit 1
fi
existing=$(gh pr list --state open --head "$branch" --json number --jq 'length')
if [[ "$existing" != 0 ]]; then
    printf 'A catalog update PR is already open.\n'
    exit 0
fi
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
curl --fail --silent --show-error --max-time 10 --max-filesize 8388608 \
    --user-agent squad-catalog https://openrouter.ai/api/v1/models > "$scratch/models.json"
python3 scripts/update-model-catalog.py --models "$scratch/models.json" \
    --write --body "$scratch/body.md"
if git diff --quiet -- catalog.json; then
    exit 0
fi
git switch -C "$branch"
git config user.name 'github-actions[bot]'
git config user.email '41898282+github-actions[bot]@users.noreply.github.com'
git add -- catalog.json
# Keep the packaged fallback metadata in sync; endpoint fallback remains a release snapshot.
cp catalog.json crates/squad-agents/src/catalog/builtin-catalog.json
git add -- crates/squad-agents/src/catalog/builtin-catalog.json
git commit -m 'chore: 🔄 update free model catalog'
expected=$(git ls-remote --heads origin "refs/heads/$branch" | awk '{print $1}')
git push --force-with-lease="refs/heads/$branch:$expected" origin "HEAD:refs/heads/$branch"
gh pr create --base "${DEFAULT_BRANCH:?default branch required}" --head "$branch" \
    --title 'chore: 🔄 update free model catalog' --body-file "$scratch/body.md"
