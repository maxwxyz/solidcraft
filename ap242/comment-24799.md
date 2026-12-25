**What AP242 can hold for data management, as input for RFC 0022**

A STEP file can carry more than shapes. About 260 of the 2407 record types of Edition 4 are about versions, variants, documents, people, approvals and changes. SolidCraft reads almost none of them. This list shows what other systems may send, so the RFC can decide what a CAD program should show, keep or leave to a data management system.

| Question of a user | In the file | Public practice or use case | Suggested role of SolidCraft |
|---|---|---|---|
| Which revision is this? | version of the part | [Assembly Structure 4.0](https://www.mbx-if.org/home/wp-content/uploads/2025/10/rec_prac_ap242xml_assy_struct_v4.0.pdf) | keep on the part (#36637) |
| Is it released, and by whom? | approval, status, date, person | same | show, never set |
| Who made it, who supplies it? | organisation, role | same, [several numbers for one part](https://www.mbx-if.org/home/wp-content/uploads/2025/02/PDM-IF_Use_case_Multi-Identifiers_v1.0.pdf) | keep as properties |
| Which variant is it for? | configuration, validity by date, lot or serial number | [Configuration Management 1.3](https://www.mbx-if.org/home/wp-content/uploads/2025/10/rec_prac_ap242xml_config_mgmt_v1.3.pdf) | name it (#36635) |
| What changed and why? | work request, work order, list of changed parts | [Change Management 0.6](https://www.mbx-if.org/home/pdm/recpractices/), a draft, and a [use case for work orders](https://www.mbx-if.org/home/wp-content/uploads/2025/02/PDM-IF_Use_case_Work_Order_v1.0.pdf) | show number, title and affected parts |
| Someone found a problem | issue with a saved view and marks on the model | [use case for visual issues](https://www.mbx-if.org/home/wp-content/uploads/2025/02/PDM-IF_Use_case_VIM_v1.0.pdf) | the most useful one for a CAD user: jump to the view and see the marks |
| May I use and pass on this part? | security class, licence, usage right | [use case for export control](https://www.mbx-if.org/home/wp-content/uploads/2026/08/PDM-IF_UseCase_ExportControl_v1.1.pdf) | always show ({{new-step-handling-notices}}) |
| Contract, project, certificate | own records | none that is public and final | name only |

All practices in this table are for the XML form. For STEP text files there is the older [PDM Schema 4.3](https://www.mbx-if.org/home/wp-content/uploads/2024/05/pdmug_release4_3.pdf), which covers parts, versions, people, approvals and documents.

**Four points for the RFC**

1. **Show, don't act.** A status from a file is a statement of the sender. It must never lock or release anything in SolidCraft.
2. **Personal data.** Approvals hold names. They should be shown when asked for, and left out of an export unless the user chooses them.
3. **Where to keep it.** If the RFC adds release state or change numbers to a design, the import should fill the same fields and not a second place.
4. **The visual issue** fits to named views and annotations that SolidCraft gets anyway (#36554, #36564). It could be a small first step with real use.

**Acceptance test for the import side:** a file with an approved part, a change request and a contract gives one line in the message with three kinds, and the details show status and date but no person's name.

I know this issue only by its title and the RFC. Please move the table where it fits best.
