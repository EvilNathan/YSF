# YSF — Rust port (subset, Fase 8)

> **Rust rewrite (clean-room)** of YSF 2.2.1 for the Rust SA-MP
> server plugin ABI v1, in [`rust/`](rust/). Written from the
> public `YSF.inc` declarations only; the original C++ source was
> not read. Original plugin by **Y_Less**, maintained by
> **kurta999**, continued by **IllidanS4 (IS4Code)** — full credit
> to them; original README below, original MPL-1.1 licence kept
> (`LICENSE`), Rust code under the same licence.
>
> **Status/QA:** 329 natives registered, 160 implemented
> (server-rules/sync-bounds/RCON-rename/nickname state, root-
> restricted file/dir, full PlayerGangZone + enter/leave
> forwards, formatted `*f` messages and core-delegated vehicle
> queries, plus per-player/vehicle/object state), 169 explicitly
> **not yet** (core-state getters the ABI does not expose, raw
> packet sending, shell `execute` refused) returning 0; 2 of 16
> forwards emitted. Details: `rust/crates/plugin-ysf/QA-LEDGER.md`.
> Build: `cargo test` in `rust/`; static feature `plugin-ysf`
> in the Rust server, or cdylib from `rust/crates/plugin-ysf`.
> Pawn include: `rust/crates/plugin-ysf/pawn/YSF.inc`.

---

YSF 2.2.1
===

![alt tag](https://travis-ci.org/IllidanS4/YSF.svg)
![alt tag](https://img.shields.io/github/downloads/IllidanS4/YSF/total.svg?maxAge=86400)

YSF is an SA:MP plugin whose purpose is to pull out maximum possibilities from the server, mainly with memory editing and hooking.

## Building
Use Visual Studio to build the project on Windows, or `make` or `make static` on Linux. For building the 0.3.DL version, define `SAMP_03DL`.

## Credits
* [Zeex](//github.com/Zeex) for [subhook](//github.com/Zeex/subhook).
* [Y_Less](//github.com/Y-Less/) for creating the original version.
* [kurta999](//github.com/kurta999/) for maintaining and updating the project for a long time.
* And countless other [contributors](//github.com/IllidanS4/YSF/graphs/contributors)...
