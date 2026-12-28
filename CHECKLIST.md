# Open work – fs-format-jscontact

Open items for this repo. Done = tick the line in the same commit that does the work.

- [ ] 21.12. Sensitive marker location decided · the library holds the marks through an extension trait, or the person module holds them; today the marker sits on the envelope and on the card: two sources of truth (decision needed)
- [ ] 21.12. Tag library version 0.1.0 · not tagged yet; registry allowed; only the tag brings it into the registry
- [ ] 21.12. vCard format behind a feature flag · the format uses a third-party vCard crate; a licence note for another crate (AGPL announced) must not be confused with it
- [ ] 21.12. Library fs-format-jscontact: add marks and vendor (sensitive marks, ADR 0029) and make inexact public, before the people copy is removed
- [ ] 21.12. Standard library for contacts (the people program's shared types) version 0.1.0 tagged, so it reaches the registry · proposed repo: fs-format-jscontact (exists, not in the repo list)

## From the format repo card (21.12.)

- [ ] 21.12. Codec JSContact card <-> profile fields (name, emails, phones, organizations, titles, addresses, notes) as a format object in the format directory, import AND export; item ids belong to the host, the codec never invents them. Model: `fs-lib-jscontact`.
- [ ] 21.12. Typed items (an email with a type, an address) map to owned part records (Address kind), not text.
- [ ] 21.12. vCard in/out through an existing crate (`calcard` first, check `jscontact`, `vcard-rs`), behind the same format object; licence note.
- [ ] 21.12. Round-trip test with the sample cards of fs-module-person (`sample_data.rs`); lossless rows listed, lossy rows named.
- [ ] 21.12. Waits for: steps 1a, 1b, 1e of the object layer (`ideas/CUT-object-layer.md`), the 0.1.0 tag of this package.
- [ ] 28.12. People triage (carry): the typed card, the checks and the JSON reader/writer are moved here with their tests (rows of `tests/`); the round-trip rows run over the 20 demo cards of the old people program once they are the `samples.toml` of the people module (one source, not copied here). vCard is the separate package `fs-format-vcard` (media type `text/vcard`, maps to the person kind); this crate keeps the plug-in traits `Importer` and `Exporter` only.
- [ ] 28.12. The format sheet: `formats.toml` (media type `application/jscontact+json`, ending `json` is shared with every JSON file, so the media type and the catalog word decide) and `metainfo.xml` (an offer of kind `format`) are the next commit once the format-sheet reader exists.

