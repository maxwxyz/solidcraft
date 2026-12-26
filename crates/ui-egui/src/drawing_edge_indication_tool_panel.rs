//! The Edge Indication tool's card and a placed one's card (#37705), on the shared drawing tool card
//! ([`crate::drawing_tool_panel`]). The tool and the indication it edits live in
//! `drawing_workspace::edge_indication`; this builds only the cards' fields and actions.

use crate::SolveApp;
use crate::dialogs::tool_body::ToolBody;
use crate::drawing_tool_panel::{self, Card};
use crate::drawing_workspace::edge_indication::{Fields, TWO};
use crate::tool_form::host::{SecondaryAction, ToolActions};
use crate::tool_form::{Control, Field};
use crate::ui_kit::Action;

const CARD: &str = "drawing:edge_indication";
const COMMAND: &str = "drawing.edge_indication";

/// The card's rows, borrowed from the tool's draft.
pub(crate) struct Rows<'a> {
    /// The body whose edge it points at, if one is picked.
    pub(crate) edge: Option<&'a str>,
    /// The next click on the sheet picks an edge.
    pub(crate) picking: bool,
    /// Why a placed one's edge isn't found.
    pub(crate) lost: Option<&'a str>,
    pub(crate) fields: &'a mut Fields,
    /// Why the fields make no symbol: OK waits, and the card says why.
    pub(crate) refused: Option<&'a str>,
    /// What the next click does, a message id.
    pub(crate) step: Option<&'static str>,
}

/// What was pressed: the edge selector or its clear, to pick another edge, and the card's button.
pub(crate) struct Answer {
    pub(crate) pick: bool,
    pub(crate) action: Option<Action>,
}

/// The tool's card while placing (Finish only, D08), else a placed one's with Cancel, Apply and OK.
pub(crate) fn card(app: &mut SolveApp, ctx: &egui::Context, placing: bool, rows: Rows<'_>) -> Answer {
    let title = tr!("cmd.drawing.edge_indication");
    let Rows { edge, picking, lost, fields, refused, step } = rows;
    let valid = refused.is_none();
    let (mut pick, mut clear) = (false, false);
    let body = |_: &mut SolveApp, body: &mut crate::dialogs::tool_body::DesktopToolBody<'_>| {
        let mut out = vec![Field::control(
            "drawing:edge_indication:edge",
            Control::Pick {
                label: "Edge",
                text: edge.unwrap_or(tr!("dialog.select")),
                active: picking,
                filled: edge.is_some(),
                tip: tr!("ui.drawing_edge_indication.pick"),
                clear_tip: "",
                handles: ["drawing:edge_indication:edge", ""],
                pick: &mut pick,
                clear: &mut clear,
            },
        )];
        if let Some(lost) = lost {
            out.push(Field::warning("lost", lost));
        }
        let allowances = [
            tr!("ui.drawing_edge_indication.plus"),
            tr!("ui.drawing_edge_indication.minus"),
            tr!("ui.drawing_edge_indication.either"),
            tr!("ui.drawing_edge_indication.two"),
        ];
        let directions = [
            tr!("ui.drawing_edge_indication.any_direction"),
            tr!("ui.drawing_edge_indication.horizontal"),
            tr!("ui.drawing_edge_indication.vertical"),
        ];
        let Fields { allowance, size, upper, lower, direction, all_round } = fields;
        let two = *allowance == TWO;
        out.push(
            Field::choice("drawing:edge_indication:allowance", tr!("ui.drawing_edge_indication.allowance"), allowance, &allowances)
                .target("drawing:edge_indication:allowance"),
        );
        let mut limit = |id, label, value| out.push(Field::text(id, label, value, "mm").target(id));
        if two {
            limit("drawing:edge_indication:upper", tr!("ui.drawing_edge_indication.upper"), upper);
            limit("drawing:edge_indication:lower", tr!("ui.drawing_edge_indication.lower"), lower);
        } else {
            limit("drawing:edge_indication:size", tr!("ui.drawing_edge_indication.size"), size);
        }
        out.push(
            Field::choice("drawing:edge_indication:direction", tr!("ui.drawing_edge_indication.direction"), direction, &directions)
                .target("drawing:edge_indication:direction"),
        );
        out.push(
            Field::toggle("drawing:edge_indication:all_round", tr!("ui.drawing_edge_indication.all_round"), all_round)
                .target("drawing:edge_indication:all_round"),
        );
        if let Some(why) = refused {
            out.push(Field::error_status("refused", why));
        }
        if let Some(step) = step {
            out.push(Field::hint(step, solidcraft_ui_text::tr_by_id(step)));
        }
        body.fields(out);
    };
    let action = if placing {
        drawing_tool_panel::placing(app, ctx, CARD, COMMAND, title, None, body)
    } else {
        let actions = ToolActions { secondary: Some(SecondaryAction::ApplyAndContinue("Apply")), ..ToolActions::confirm(valid) };
        drawing_tool_panel::show(app, ctx, Card { key: CARD, command: COMMAND, title, actions }, body)
    };
    Answer { pick: pick || clear, action }
}
