# Make crate settings follow the 1% interface scale step (Q119)

- Branch: `claude/project-thread-rq6hjq`. PR: pull request 55.
- State: claimed. The spec change for Q119 on this branch removed "in steps of 5" from the example settings file of section 12.11, and the test `the_default_file_is_the_block_of_the_spec_byte_for_byte` in crate `settings` compares the default file with that block, so the checks of pull request 55 fail until the code follows.
- Next action: change the tests of crate `settings` to the 1% step (they must fail first), then the range table, the load rounding and the default file's comment; run the gate; close with a log entry.
- Tried and ruled out: keeping the old comment in the spec's example file (it would contradict the table below it).
- Waiting on treemom: nothing new. Q81 and Q83 to Q85 stay open as before.
- Last verified: `python3 context/check.py`, all checks passed, 2026-12-10 UTC.
