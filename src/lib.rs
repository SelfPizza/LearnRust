pub mod my_module;
pub mod my_other_module;

pub mod my_module_from_lib {
    pub fn some_function() {
        println!("function call from lib.rs");
    }

    fn string_generator() -> String {
        String::from("function call from a nested module")
    }

    pub mod nested_module {
        pub fn some_function() {
            let s = super::string_generator(); // -> fetch from parent
            println!("{s}");
        }
    }
}
