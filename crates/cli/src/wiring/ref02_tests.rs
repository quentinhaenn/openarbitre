//! REF-02 test, kept out of the `#[path]` module so its graph id equals its runtime path.
use anvil_agents::chantier::State as P;

use crate::modules::agents::chantier::tests::{STD_X, fx_builtin, txt};

// CTDD: REF-02, DA-13
#[test]
fn a_machine_launch_without_accepted_permissions_is_refused_by_its_id_and_the_phase_stays() {
    let f = fx_builtin("machine-unaccepted");
    f.put_field(
        "card",
        &anvil_agents::key::scoped("p", "devil-advocate"),
        "digest",
        "0000000000000000",
    );
    let out = f.validated(STD_X, "full");
    assert_eq!(txt(&out, "launched"), "");
    assert_eq!(txt(&out, "launch_refused"), "permissions_not_accepted");
    assert_eq!(
        txt(&out, "launch_refused_message"),
        "the devil-advocate permissions are not accepted for project p: accept them in Settings > Agents"
    );
    assert_eq!(f.sim.launched().len(), 0);
    let da = &f.get("st-9").phases[1];
    assert_eq!((da.name.as_str(), da.state), ("da", P::InProgress));
    assert_eq!(
        f.session_ids().len(),
        1,
        "no session record of the refused launch"
    );
}
