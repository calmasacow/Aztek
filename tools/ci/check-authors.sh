#!/usr/bin/env bash
# Fails when a commit in the range is authored or committed by an AI tool or under a placeholder identity (a name or
# address left as template text, or an address with no @ in it), or carries AI attribution in the message:
# tools/ci/check-authors.sh <base> <head> [exclude-ref]. CI runs it on every push and pull request;
# tools/git-hooks/pre-push runs it before a push leaves the machine.
#
# The optional exclude-ref removes commits already reachable from it. Branch pushes pass origin/main so that merging
# main into a branch does not re-check main's history as if the pusher had written it; without it, every merge of main
# reports the whole of main's past and fails.
set -euo pipefail
base=$1 head=$2 exclude=${3:-}
args=()
if [ -n "$base" ] && ! [[ "$base" =~ ^0+$ ]]; then
  args+=("$base..$head")
else
  args+=("$head")
fi
if [ -n "$exclude" ] && git rev-parse --verify -q "$exclude" >/dev/null; then
  args+=("--not" "$exclude")
fi

bad_id='(noreply@anthropic\.com|@anthropic\.com|^claude$|^claude\[bot\]|claude-code)'
placeholder='(from above|your name|your email|^name$|^email$|^unknown$|^$)'
bad_msg='(co-authored-by:.*(claude|anthropic)|claude\.ai/code|generated with \[?claude)'

fail=0
while IFS=$'\t' read -r sha an ae cn ce; do
  for id in "$an" "$ae" "$cn" "$ce"; do
    if grep -Eqi "$bad_id" <<<"$id"; then
      echo "::error::$sha is authored or committed as '$an <$ae>' / '$cn <$ce>': commit as yourself."
      fail=1
      break
    fi
  done
  if grep -Eqi "$placeholder" <<<"$an" || grep -Eqi "$placeholder" <<<"$cn" || ! [[ "$ae" == *@* && "$ce" == *@* ]]; then
    echo "::error::$sha is authored or committed as '$an <$ae>' / '$cn <$ce>', a placeholder: set git's user.name and user.email to your own."
    fail=1
  fi
  if git log -1 --format=%B "$sha" | grep -Eqi "$bad_msg"; then
    echo "::error::$sha carries AI attribution in its message: take the trailer or link out."
    fail=1
  fi
done < <(git log --format=$'%H\t%an\t%ae\t%cn\t%ce' "${args[@]}")
[ "$fail" = 0 ] && echo "Authors checked: ${args[*]}"
exit "$fail"
