//! Binary for building schema files from odra contracts.
#![allow(unused_imports, clippy::single_component_path_imports)]
use stakepot_contract;

fn main() {
    odra_build::build_schema();
}
