#!/usr/bin/env bash
# Commit the changes in a checkout of main and merge them into main, for the Release workflow.
# Usage: merge-into-main.sh <branch> <title> <description>   (needs GH_TOKEN)
#
# main only takes pull requests, so the changes go in as one that this script merges itself.
# Its commit says [skip ci], and the squash on main gets the plain title: GitHub still starts CI
# for a pull request made with the workflow token, and this merges it and deletes its branch
# before that run can check it out, which leaves a failed run. A branch or PR left by a failed
# run is reused, and GitHub may need a moment to see the PR as mergeable.
set -euo pipefail
branch="$1" title="$2" description="$3"

git config user.name "github-actions[bot]"
git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
git switch -c "$branch"
git commit -am "$title [skip ci]"
git push --force origin "$branch"
if [ "$(gh pr view "$branch" --json state --jq .state 2>/dev/null)" != OPEN ]; then
    gh pr create --base main --title "$title" --body "$description"
fi
for attempt in 1 2 3 4 5; do
    gh pr merge "$branch" --squash --delete-branch --subject "$title" && exit 0
    sleep 5
done
exit 1
