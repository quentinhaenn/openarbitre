//! `structural` analyzer (ST-206 RG-ST206-3x).

use crate::comparison::{Analyzer, Context, Output};

pub struct Structural;

impl Analyzer for Structural {
    fn name(&self) -> &'static str {
        "structural"
    }
    fn version(&self) -> &'static str {
        "1"
    }
    fn run(&self, _ctx: &Context) -> Result<Output, String> {
        unimplemented!("ST-206 T-11/T-12")
    }
}
