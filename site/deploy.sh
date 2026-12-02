#!/bin/sh
# Builds site/ and publishes it to the gh-pages branch, which GitHub Pages serves.
# shortcut: a manual push because Actions are blocked on the account (billing); once they run,
# set Pages' source to "GitHub Actions" and .github/workflows/pages.yml deploys on push.
set -eu
cd "$(dirname "$0")"
bun install --frozen-lockfile
bun run build
rev=$(git rev-parse --short HEAD)
out=$(mktemp -d)
cp -R dist/. "$out"/
rm -f "$out/shivir-demo.gif" # only the README uses it
touch "$out/.nojekyll"
git -C "$out" init -q -b gh-pages
git -C "$out" add -A
git -C "$out" commit -q -m "Deploy site from $rev"
# gh-pages holds only the latest build, so it is replaced each time.
git -C "$out" push -q -f https://github.com/khan-umirzakoff/shivir.git gh-pages
rm -rf "$out"
echo "Deployed $rev to https://khan-umirzakoff.github.io/shivir/"
