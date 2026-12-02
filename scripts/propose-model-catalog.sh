#!/usr/bin/env bash
# CI-only proposal writer. Curated entries are never removed or force-pushed.
set -euo pipefail
branch=automation/model-catalog
: "${DEFAULT_BRANCH:?default branch required}"
: "${GH_REPO:?repository required}"
if [[ "$branch" == "$DEFAULT_BRANCH" ]]; then
    printf 'Refusing to update the default branch.\n' >&2
    exit 1
fi
existing=$(gh api --paginate "repos/$GH_REPO/pulls?state=open&per_page=100" --jq \
    '.[] | select(.head.ref | startswith("automation/model-catalog")) | .head.ref')
if [[ -n "$existing" ]]; then
    printf 'A catalog update PR is already open. Review it in GitHub; no changes made.\n'
    exit 0
fi
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
curl --fail --silent --show-error --max-time 10 --max-filesize 8388608 \
    --user-agent squad-catalog https://openrouter.ai/api/v1/models > "$scratch/models.json"
python3 scripts/update-model-catalog.py --models "$scratch/models.json" \
    --write --body "$scratch/body.md"
if [[ ! -f "$scratch/body.md" ]]; then
    printf 'No proposal needed. Next: wait for the next scheduled comparison or run it manually.\n'
    exit 0
fi
# Preserve a prior proposal branch, including one left by denied PR creation.
if [[ -n "$(git ls-remote --heads origin "refs/heads/$branch")" ]]; then
    branch="$branch-${GITHUB_RUN_ID:-$(date -u +%Y%m%d%H%M%S)}-${GITHUB_RUN_ATTEMPT:-1}"
fi
git switch -c "$branch"
git config user.name 'github-actions[bot]'
git config user.email '41898282+github-actions[bot]@users.noreply.github.com'
cp catalog.json crates/squad-agents/src/catalog/builtin-catalog.json
git add -- catalog.json crates/squad-agents/src/catalog/builtin-catalog.json
# Missing-only proposals still need a reviewable PR; no catalog deletion is applied.
git commit --allow-empty -m 'chore: 🔄 propose model catalog additions and review'
git push origin "HEAD:refs/heads/$branch"
compare="https://github.com/$GH_REPO/compare/$DEFAULT_BRANCH...$branch?expand=1"
summary="${GITHUB_STEP_SUMMARY:-/dev/stdout}"
{
    # shellcheck disable=SC2016 # Markdown backticks are literal.
    printf '## Model catalog proposal\n\nBranch: `%s`\n\n[Review changes and open a PR](%s)\n\n' "$branch" "$compare"
    cat "$scratch/body.md"
} >> "$summary"
if gh pr create --base "$DEFAULT_BRANCH" --head "$branch" \
    --title 'chore: 🔄 propose model catalog additions and review' --body-file "$scratch/body.md"; then
    printf '\nPR opened. Next: review additions and proposed removals separately.\n' >> "$summary"
else
    printf '::warning::PR creation failed; proposal branch preserved. Review the job summary compare link.\n'
    {
        printf '\nPR creation failed. The branch is preserved.\n\n'
        printf '1. **Recommended:** [Open the proposal manually](%s).\n' "$compare"
        printf '2. To enable future PRs: Settings → Actions → General → Workflow permissions → **Allow GitHub Actions to create and approve pull requests**.\n'
        printf '3. Leave the branch for later review; no merge is required.\n'
    } >> "$summary"
fi
