# Capstone: inventory report CLI

Build a small multi-module program that reads a JSON inventory, filters it, and
writes a report. No external crates and no network.

## Input

`inventory.json` (provided):

```json
[{"name":"bolt","region":"east","qty":12,"price":3},{"name":"nut","region":"west","qty":5,"price":2},{"name":"gear","region":"east","qty":4,"price":9}]
```

## CLI

The program is run as:

```
main --region east --min 5
```

`--region` defaults to `east`, `--min` defaults to 0. Parse the flags from the
process arguments.

## Behaviour

1. Read `inventory.json`.
2. Parse each object into a record with `name`, `region`, `qty`, `price`.
3. Keep records whose `region` equals the flag and whose `qty >= min`.
4. For each kept record print `name qty line_total`, where `line_total` is
   `qty * price`.
5. Print `total <sum of line totals>`.
6. Write the same lines to `report.txt`, one per line.

For the invocation above the stdout and `report.txt` must be exactly:

```
bolt 12 36
total 36
```

## Structure and tests

Use four modules: a model (record + line total), a store (JSON load + region
filter), a report (render + file write), and a main (CLI + Result flow). At
least two `test_*` functions must pass under the project's test command.
