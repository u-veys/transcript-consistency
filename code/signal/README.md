# Signal Desktop PoC Code

Our PoC code is based on Signal Desktop's version
`7.80.1` (commit `1cfb4ae17ab2ed59728f0416193d493fe508f928`, tagged `v7.80.1`).

We supply two repositories:
- One for simple sender key distribution message (SKDM) exclusions with forced
retry requests followed by the resend of a modified message using the client fan-out recovery path (`poc-skdm/`)
- One implementing exclusions and overrides for server and client fan-out only
with more advanced features (`poc-groups/`).

For both repositories, follow the `README.md` and use the
two Python scripts for the container (`build-container.py` and
`start-container.py`) followed by a `just run` command inside
the container's graphical VNC session.
