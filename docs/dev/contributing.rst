Contributing
============

Development setup
-----------------

.. code-block:: bash

   git clone https://github.com/mkhellat/wifi-radar.git
   cd wifi-radar
   ./configure --with-docs
   make

This project uses the classic ``./configure && make`` workflow. The committed
``Makefile.in`` template is converted into a machine-specific ``Makefile`` by
``./configure``.

For Rust workspace work you also need a recent Rust toolchain
(``rustc`` / ``cargo``, edition 2021, MSRV 1.75+). Optional: ``maturin`` in
the project venv for the PyO3 façade.

Running checks
--------------

.. code-block:: bash

   make check          # ruff + mypy + pytest
   cargo test --workspace
   make docs           # sphinx-build -W

   # or individual Python checks
   make lint
   make typecheck
   make test

Python checks must pass before submitting Python changes. Rust changes need
``cargo test --workspace``. CI runs the Python matrix (3.11–3.13) and a
``rust-workspace`` job (``cargo test --workspace``). A third job,
``native-pyo3``, builds ``wifi_radar_native`` with maturin on Python 3.12
(``maturin develop --features extension-module`` from
``crates/wifi-radar-py``) and runs pytest, so the native tests execute
instead of skipping.

Code style
----------

**Python**

- **Line length**: 100 characters
- **Formatting**: follow ruff defaults (``make format`` if needed)
- **Imports**: sorted by ruff (isort-compatible)
- **Type annotations**: all public functions must have complete type hints
  (enforced by mypy strict mode)
- **Docstrings**: required for modules and public functions (Google style)

**Rust**

- Prefer small, documented public APIs (``#![deny(missing_docs)]`` on library
  crates)
- Match existing module layout under ``crates/``
- Keep ScanBackend passive-only — no injection helpers

Commit messages
---------------

- Use imperative mood ("Add feature", not "Added feature")
- Prefer an area tag when helpful (``tui:``, ``py:``, ``docs:``, ``core:``)
- First line: concise summary (≈50–72 chars)
- Body: explain *why*, then *what*, then how to verify
- One reviewable design step per commit (prefer 1–3 related files)
- Do not use "one code mega-commit + one docs mega-commit" as the only split

Scope rules
-----------

- **Passive observation only.** No deauth, injection, association, or cracking.
- **Linux / nl80211 only.** No Windows, macOS, or cross-platform abstractions.
- **Shipping Python package:** stdlib-only at runtime for the curses app.
  The optional ``wifi_radar_native`` extension is a separate Maturin artefact.
- **Do not add attack features.** This is a monitoring tool, not a pentest suite.
- **Never commit** local agent notes: ``CHECKPOINT.md``, ``CLAUDE.md``,
  ``.cursor/``, ``plans/``.

Public sample fixtures
----------------------

``crates/wifi-radar-core/tests/fixtures/uji_rem/`` is a redacted
conversion of UJI radio-environment map cells (Zenodo DOI
10.5281/zenodo.7193602, CC-BY-4.0), first CSV row only. It started
as A1 and H6 and now also includes Combined cells E8, F5, J7, L8,
and M5, plus the Combined_Eval point ``x8.85y4.1``. It landed for
issue #75 so a fusion test can replay a real indoor RSSI sample
against ``truth.json``. The numbers are not survey-grade: sniffer
poses were transcribed from the floorplan, ``RSSI_i`` is assumed
to be station *i*, and ESP32 RSSI is not ``iw``.

A wider public sample is still not a substitute for a private
multi-node RF capture. One office, one controlled emitter, no
bearing, and a path-loss model that was not fit to these radios
do not stand in for that dataset. The vendor zip and the raw
capture tree stay private. Do not commit them, and do not commit
``wifi-radar-captures/``, ``research_notes/``, or ``reports/``.

Mirrors and landing path
------------------------

The project is mirrored on two remotes with **different landing rules**:

- **GitHub** (origin): https://github.com/mkhellat/wifi-radar —
  reviewable work lands on ``main`` via **pull requests** (a coherent
  collection of atomic commits). Do not push feature work straight to
  ``origin/main``.
- **Codeberg**: https://codeberg.org/mkhellat/wifi-radar —
  keep **atomic one-SHA pushes** so the Codeberg activity log stays
  step-by-step readable.

Typical flow:

1. Branch from ``main`` (``topic/short-name``).
2. One reviewable design step per commit (prefer 1–3 related files).
3. After each commit, push that single SHA to the **same branch on
   Codeberg** before starting the next commit.
4. When the collection is ready, open a GitHub PR into ``main``.
5. After the PR merges, sync ``codeberg/main`` (still one SHA at a time
   when replaying several commits).

On networks that need it, prefix remote git/ssh with ``proxychains4 -q``.

Pull request body (GNU / Savannah style)
----------------------------------------

Write PR descriptions for human reviewers, in the spirit of GNU Savannah
patch mail and ChangeLog notes — not a paste of commit subjects alone.

Include:

- **Purpose** — what problem this collection solves (one short paragraph).
- **Motivation** — why the change is needed now / what was wrong before.
- **Changes** — file-oriented notes (``* path:`` imperative summary),
  grouped if the PR spans several commits.
- **How to verify** — commands reviewers can run (``make check``,
  ``cargo test --workspace``, ``sphinx-build -W``, demo TUI, etc.).

Keep the PR scoped to one coherent theme (e.g. “nl80211 scan MVP”, not
“nl80211 + polar TUI + multi-node”).

Prefer merge or rebase onto ``main`` so atomic commits stay visible; do
not squash a stack that was authored as separate reviewable steps.

License
-------

The SPDX identifier for this project is ``GPL-3.0-or-later``.
The canonical text is ``LICENSES/GPL-3.0-or-later.txt``. The root
``LICENSE`` file is the same GPLv3 document, so a forge that only
scans that path still finds a license. ``REUSE.toml`` (closest
precedence) annotates sources, docs, crates, tests, and build files.
Rust files under ``crates/`` and Python modules under
``src/wifi_radar`` repeat the grant in SPDX headers. The UJI REM
JSON sample under ``crates/wifi-radar-core/tests/fixtures/uji_rem/``
is derived data under CC-BY-4.0 (see ``ATTRIBUTION.md`` there and
the matching ``REUSE.toml`` annotation). Those files are not
relicensed as GPL. The conversion notes beside them stay
``GPL-3.0-or-later``.

GitHub's license API reports ``GPL-3.0`` for that GPLv3 document.
It may keep doing so. Cargo, ``pyproject.toml``, and ``reuse lint``
are the identifiers to trust. Check with::

   reuse lint
   gh api repos/mkhellat/wifi-radar --jq .license.spdx_id
