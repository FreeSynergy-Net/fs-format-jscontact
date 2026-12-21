# Checklist of fs-format-jscontact

What is left to complete THIS repo (see the rules of the central checklist; an item that changes two or more repos stays there).

## Open

- [ ] 21.12. Repo set up: one package, `Pattern:` lines, Windows check job from the first commit.
- [ ] 21.12. Codec JSContact card <-> profile fields (name, emails, phones, organizations, titles, addresses, notes) as a format object in the format directory, import AND export; item ids belong to the host, the codec never invents them. Model: `fs-lib-jscontact`.
- [ ] 21.12. Typed items (an email with a type, an address) map to owned part records (Address kind), not text.
- [ ] 21.12. vCard in/out through an existing crate (`calcard` first, check `jscontact`, `vcard-rs`), behind the same format object; licence note.
- [ ] 21.12. Round-trip test with the sample cards of fs-module-person (`sample_data.rs`); lossless rows listed, lossy rows named.
- [ ] 21.12. Waits for: steps 1a, 1b, 1e of the object layer (`ideas/CUT-object-layer.md`), the `fs-lib-jscontact` 0.1.0 tag.
