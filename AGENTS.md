# Agent instructions

Read these two files in full first:

@context/README.md
@context/todo.md

Rules that cannot wait:

1. **Spec before code.** Until `SPECS.md` has been committed alone and is on the default branch, do not create, change or delete any file matching `src/**`, `**/*.rs`, `Cargo.toml`, `Cargo.lock` or `build.rs`, on any branch. The one exception is described in `context/setup.md`.
2. **Never commit to the default branch.** Every change goes on a branch and through a pull request that the reviewer merges. Never merge your own.
3. **Run `python3 context/check.py`** at the start of a session and before every push, and read all of its output.
4. **Claim and close work.** A branch's first commit adds its work file in `context/work/`; its closing commit deletes that file and adds an entry in `context/log/`.

Everything else, including the session routine and which source wins, is in `context/setup.md`.
