mod priv_submodule;
pub mod pub_submodule;

pub fn fn_my_module_public() {
    println!("fn my_module");
    priv_submodule::fn_priv_submodule();
}
