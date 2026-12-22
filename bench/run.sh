#!/bin/sh
# Every benchmark, in one run: the corpora fetched if they are missing, then micro, suite, corpus,
# answers, keywords and size, each writing its results/; then results/latest.md (latest.sh), the tables of
# docs/ (docs.sh), the README's chart (charts.sh), and the run held to budgets.json. A figure the
# README gives is copied from results/ by hand; nothing else is. Nothing else should run meanwhile.
set -eu
cd "$(dirname "$0")"
[ -d data/suite/.git ] && [ -d data/jsonschemabench/.git ] || ./fetch.sh
# Only what is measured is built for speed (a minute or two of LTO each); what is judged, counted
# or drawn says the same however it is built.
cargo build --quiet --release --bin micro --bin corpus --bin answers
cargo build --quiet --bin suite --bin keywords --bin check --bin charts
# What is timed runs alone, one after the other; the rest side by side.
target/release/micro > /dev/null
target/release/corpus > /dev/null
pids=
for bench in release/answers debug/suite debug/keywords; do
    "target/$bench" > /dev/null &
    pids="$pids $!"
done
for pid in $pids; do wait "$pid"; done
./size.sh > /dev/null
./latest.sh
./docs.sh
./charts.sh
target/debug/check
