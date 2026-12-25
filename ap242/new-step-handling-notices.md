STEP import: show export control, usage rights and signatures stated in the file

### What are you trying to do

A customer sends an assembly. Inside the STEP file, one part is marked with a security class, or with an export licence for certain countries. SolidCraft opens the file and says nothing. I put the part into my design, upload it, and find out about the mark later from someone else.

It is the same with a signed file. I don't learn that it was signed, and after an export the signature is gone.

### What a file can say

| What | Where in the file | Public guidance |
|---|---|---|
| Security class of a part or document, with level and purpose | `security_classification`, in AP203 files too | [Assembly Structure 4.0](https://www.mbx-if.org/home/wp-content/uploads/2025/10/rec_prac_ap242xml_assy_struct_v4.0.pdf), 4.6.23, for the XML form |
| Export licence: who, where, from when to when | in the XML form | use case [Export Control 1.1](https://www.mbx-if.org/home/wp-content/uploads/2026/08/PDM-IF_UseCase_ExportControl_v1.1.pdf), July 2026 |
| Usage rights | `information_right`, `information_usage_right`, `applied_usage_right` | none. The structure practice leaves them out for now |
| How long data must be kept | `retention` | none |
| Digital signature of the file | a `SIGNATURE` section after the data ([ISO 10303-21](https://www.iso.org/standard/63141.html)) | none |

The use case says that such marks must be visible at once to anybody who uses the data. Today SolidCraft shows none of them. The signature section is skipped in [`p21.rs`](https://github.com/tangency-labs/solidcraft/blob/47d91ba1d84e0b78e2f288ce1e6621805e85f92a/solidcore/crates/solidcore-record/src/step/p21.rs#L1370).

### How you imagine it working

After the import I see one message at the top of the list:

> This file states handling rules for 1 part: security class "confidential". Bracket, revision C.

1. **Quote, don't judge.** SolidCraft shows name, level, purpose, licence number, dates and the parts they belong to, exactly as written. It never says that something is allowed or forbidden.
2. **Ignore empty defaults.** Old AP203 files often carry such a record without a purpose, because that protocol asks for one. A public test file in our own fixtures says `confidential` with an empty name and an empty purpose. So records without any name and purpose go into the details, not into the message.
3. **Signature.** "The file has 1 signature. SolidCraft didn't check it." Name of the signer if the certificate can be read without extra dependencies, otherwise only the count.
4. **Keep the marks with the part**, as text in the part's properties. An export writes a header note only if the user asks for it.
5. The reply of `file.insert_step` and `doc.open` has a list `handling` with kind, text, target and dates, so a script can stop on it.

**Before an export**, a design that contains such a part says so once: "1 part came from a file with handling rules". It doesn't block.

### Limits

- No legal check, no blocking, no list of countries or licence rules.
- SolidCraft doesn't verify certificates in this proposal. #39239 already says that signatures are never carried along, because an export is another file.
- A part without a mark isn't "free to use". The message never says that.

### Acceptance tests

- [ ] A file with a named security class on one of two parts gives one message with the class and the part.
- [ ] A file with an empty default record gives no message, and the details list it.
- [ ] A file with a signature section opens as before and names one signature.
- [ ] The same class on a part that is placed ten times is listed once with ten placements.
- [ ] The app, the command line and MCP give the same list.
- [ ] Text of 10,000 characters in such a record is shortened in the message.

### Small PRs, in this order

1. Name signature, anchor and reference sections when they are skipped. Very small.
2. Read `security_classification` with its level and its target. New reply field `handling`.
3. Usage rights and retention by name.
4. The same list from the XML form, after #39705.
5. Keep the marks as part properties and add the reminder on export.

**Questions for the maintainers**

1. **Is a message enough, or should there be a mark on the part in the Browser?** I recommend the message and the properties first.
2. **Should the export write the mark back as data?** I recommend waiting for #39239, which keeps such records unchanged. A rewritten security class could be wrong.

### Related work

#13736 (index), #39233 (message about unused records), #39239 (keep records), #24799 (data management).
