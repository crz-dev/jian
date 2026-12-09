Write a complete 4-file Rust (edition 2021, standard library only) app for
CAPSTONE.md. Return the files with these exact markers and nothing else (no
fences, no explanation):

=== model.rs ===
<file>
=== store.rs ===
<file>
=== report.rs ===
<file>
=== main.rs ===
<file>

Requirements: `mod` declarations; parse the JSON yourself (no serde); read
inventory.json; accept --region and --min from std::env::args; filter; print
`name qty line_total` then `total N`; write the same lines to report.txt;
include at least two #[test] functions. Use no external crates.

CAPSTONE.md:
Build a small multi-module program that reads `inventory.json`, filters it, and
writes a report. No external crates and no network.
Input: `[{"name":"bolt","region":"east","qty":12,"price":3},{"name":"nut","region":"west","qty":5,"price":2},{"name":"gear","region":"east","qty":4,"price":9}]`
CLI: `main --region east --min 5`; --region defaults east, --min defaults 0.
For each kept record (region matches and qty >= min) print `name qty line_total`
(line_total = qty*price), then `total <sum>`, and write the same lines to
report.txt. For the invocation above stdout and report.txt must be exactly:
bolt 12 36
total 36
