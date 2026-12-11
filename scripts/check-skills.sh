#!/usr/bin/env bash
# Checks the contributor skills against the router in AGENTS.md (the "Skills" table):
# every folder in .agents/skills has a SKILL.md whose `name:` is the folder's name and which has a
# `description:`, AGENTS.md and the skills README both list it, and every skill AGENTS.md names
# exists. Run from the repository root: bash scripts/check-skills.sh
set -u

skills_dir=".agents/skills"
router="AGENTS.md"
index="$skills_dir/README.md"
failed=0

fail() {
  echo "check-skills: $1" >&2
  failed=1
}

[ -f "$router" ] || { echo "check-skills: run from the repository root ($router not found)" >&2; exit 2; }
[ -f "$index" ] || fail "$index is missing"

count=0
for dir in "$skills_dir"/*/; do
  [ -d "$dir" ] || continue
  name=$(basename "$dir")
  file="$skills_dir/$name/SKILL.md"
  count=$((count + 1))
  if [ ! -f "$file" ]; then
    fail "$file is missing"
    continue
  fi
  [ "$(head -n 1 "$file" | tr -d '\r')" = "---" ] || fail "$file does not start with front matter (---)"
  declared=$(sed -n '2,/^---[[:space:]]*$/p' "$file" | tr -d '\r' | sed -n 's/^name:[[:space:]]*//p' | head -n 1)
  [ "$declared" = "$name" ] || fail "$file: name is '$declared', the folder is '$name'"
  sed -n '2,/^---[[:space:]]*$/p' "$file" | grep -q '^description:[[:space:]]*[^[:space:]]' || fail "$file has no description"
  grep -qF "$file" "$router" || fail "$router does not list $file"
  [ ! -f "$index" ] || grep -qF "$name/SKILL.md" "$index" || fail "$index does not list $name"
done

[ "$count" -gt 0 ] || fail "no skills found in $skills_dir"

while IFS= read -r path; do
  [ -f "$path" ] || fail "$router names $path, which does not exist"
done < <(grep -oE '\.agents/skills/[a-z0-9-]+/SKILL\.md' "$router" | sort -u)

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo "check-skills: $count skills, all listed in $router and $index"
