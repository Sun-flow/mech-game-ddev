# Threads test what they touched; GitHub runs the whole suite

| # | Decision | Source | Specified in |
| --- | --- | --- | --- |
| A259 | A branch runs the format check, the lints and the tests of what it touched before a push; GitHub's checks run the whole gate and the golden digests on every pull request, and the branch fixes what they report. treemom: "threads can test what they touched, but leave the rest for github" ([decision note](../context/decisions/2026-12-26-github-runs-the-whole-suite.md)). No test is removed, and a pull request still merges only when every check passes. | CQ1, D21 | 2.1, 13.8 |
