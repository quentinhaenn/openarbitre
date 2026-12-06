#!/usr/bin/env bash
# Throwaway demo data. Usage: prototype/seed.sh (rebuilds prototype/data; stop serve first)
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT=$PWD
A=$ROOT/target/debug/arbitre
export ARBITRE_STORE=$ROOT/prototype/data/arbitre.db
rm -rf prototype/data/arbitre.db* prototype/data/copies
mkdir -p prototype/data/copies
C=$ROOT/prototype/data/copies
for p in bulq-app search-api docs-site; do
  mkdir -p "$C/$p"
  git -C "$C/$p" init -q -b main
  git -C "$C/$p" -c user.name=demo -c user.email=d@e.x commit -q --allow-empty -m init
done
$A module enable --module agents >/dev/null
dep() { $A agents gesture "$@" >/dev/null; }

# own items
$A plan add "Prepare the Tuesday demo" --priority high --urgent yes --due 2026-12-08 --minutes 90 >/dev/null
$A plan add "Reply to the audit questions" --priority normal --due 2026-12-07 --minutes 45 >/dev/null
$A plan add "Review the new pricing page copy" --priority low --minutes 20 >/dev/null

# agent gestures: 3 projects (repo = project), several categories and scopes
dep authorize --tool claude --repo bulq-app --copy "$C/bulq-app" --title "Merge PR #212: supplier filters" \
  --command "gh pr merge 212 --squash" --object "code_review:acme/bulq-app#212" --scope merge
dep authorize --tool codex --repo bulq-app --copy "$C/bulq-app" --title "Merge PR #212 after a rebase" \
  --command "gh pr merge 212 --rebase" --object "code_review:acme/bulq-app#212" --scope merge
dep authorize --tool claude --repo bulq-app --copy "$C/bulq-app" --chantier ch-hotfix --title "Deploy the login hotfix to production" \
  --command "./deploy.sh prod login-hotfix" --scope production --object "other:login-hotfix"
dep authorize --tool claude --repo search-api --copy "$C/search-api" --title "Run the index migration on preprod" \
  --command "make migrate ENV=preprod" --scope preprod --object "other:index-migration"
dep authorize --tool codex --repo docs-site --copy "$C/docs-site" --title "Publish the draft release notes" \
  --command "gh release create v0.9 --draft" --scope draft --object "other:release-v0.9"
dep authorize --tool claude --repo search-api --copy "$C/search-api" --chantier ch-pr --title "Open the PR for the ranking change" \
  --command "gh pr create --fill" --scope draft --object "code_review:acme/search-api#57"
dep by-hand --tool claude --repo bulq-app --copy "$C/bulq-app" --chantier ch-secret --title "Add the payment API key in the console" \
  --category secret --address https://console.example.com/keys --step "Open the keys page" --step "Create a key named bulq-app" --step "Paste it in the vault"
dep decide --tool claude --repo docs-site --copy "$C/docs-site" --chantier ch-q --title "Choose the docs search engine" \
  --question "Which search engine should the docs use?" --option "a=Built-in, simple" --option "b=Hosted, faster to set up" --category decision
echo seeded
