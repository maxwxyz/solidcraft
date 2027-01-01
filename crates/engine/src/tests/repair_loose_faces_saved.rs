//! Repair Parts that patched the holes of a part with a void, or with a loose curved sheet over it,
//! saved by 0.79.0 (#39294).
use super::*;

/// `name`, saved by SolidCraft 0.79.0 with a body of `saved` (mm³, mm²), opens as it was saved and is
/// then built again as `rebuilt` (mm³, mm², faces), which the open says.
#[track_caller]
fn comes_back(name: &str, body: &str, saved: [f64; 2], rebuilt: ([f64; 2], u64)) -> Session {
    #[track_caller]
    fn holds(s: &mut Session, when: &str, body: &str, [volume, area]: [f64; 2], faces: u64) {
        let m = run(s, "inspect.measure", json!({}));
        let [b] = m["bodies"].as_array().unwrap().as_slice() else { panic!("{when}: {m}") };
        assert_eq!((b["name"].as_str(), b["faces"].as_u64(), b["closed"].as_bool()), (Some(body), Some(faces), Some(true)), "{when}: {m}");
        assert!(rel(b["volume_mm3"].as_f64().unwrap(), volume) < 1e-9 && rel(b["area_mm2"].as_f64().unwrap(), area) < 1e-9, "{when}: {m}");
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests/fixtures").join(name);
    let mut s = Session { open_stale: Some(Box::new(|_| panic!("nothing view-only is shown"))), ..Session::default() };
    run(&mut s, "doc.open", json!({"path": path}));
    holds(&mut s, "shown as saved", body, saved, 12);
    let said = s.settle_recheck(true).join(" ");
    assert!(said.contains("came out differently") && said.contains("shown as rebuilt, not kept as saved"), "{said}");
    assert!(s.model.results.iter().all(|r| r.error.is_none()), "{:?}", s.model.results);
    holds(&mut s, "rebuilt", body, rebuilt.0, rebuilt.1);
    s
}

/// `repair-void-missing-a-face-0.79.0.sc`: a box of 20 x 20 x 10 mm with a void of 10 x 10 x 6 mm
/// whose top was taken away, and a Repair Part that patches it. 0.79.0 made the void a second solid:
/// 4000 + 600 mm³. It is a void: 4000 - 600 mm³, with the same 1600 + 440 mm².
#[test]
fn a_void_0_79_0_filled_comes_back_empty() {
    let s = comes_back("repair-void-missing-a-face-0.79.0.sc", "H", [4600.0, 2040.0], ([3400.0, 2040.0], 12));
    // The void missed a face: it was no solid.
    assert!(s.model.results.iter().all(|r| r.warning.is_none()), "{:?}", s.model.results);
}

/// `repair-curved-loose-cap-0.79.0.sc`: a STEP part, the same box without its top and a cap of a ball
/// 4 mm over it, and a Repair Part that patches its holes. 0.79.0 closed the cap to a lens beside the
/// box. The cap is left out, and the repair says so.
#[test]
fn a_loose_cap_0_79_0_closed_to_a_lens_is_left_out() {
    let s = comes_back("repair-curved-loose-cap-0.79.0.sc", "Part", [4_280.998_127_582_765, 2_047.873_378_126_919], ([4000.0, 1600.0], 6));
    let said: Vec<&str> = s.model.results.iter().filter_map(|r| r.warning.as_deref()).collect();
    assert!(said.iter().any(|w| w.contains("1 loose face was left out.")), "{said:?}");
}
