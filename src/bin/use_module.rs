use learn_rust::my_module;
use learn_rust::my_module::pub_submodule;
mod docstring;

use learn_rust::my_module_from_lib::nested_module;
use learn_rust::my_other_module;
use my_crate::my_crate_module;
use std::{cmp::Ordering, io};

use rand::{RngExt, rng};

fn main() {
    println!("Hello, world!");
    my_module::fn_my_module_public();
    pub_submodule::fn_my_submodule_public();
    docstring::some_function(0);
    my_other_module::file::foo();
    nested_module::some_function();
    my_crate_module::fn_my_crate_module();

    let r = rng().random_range(1..3);
    println!("{r}")
}
