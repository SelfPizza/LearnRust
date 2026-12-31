// enum Result<T, E> {
//     Ok(T),
//     Err(E),
// }

use rand::distr::uniform::Error;
use std::fs::File;
use std::{env, fs, io};

fn main() {
    let i_want_a_crash = false;
    if i_want_a_crash {
        panic!("crash and burn")
    }

    let result_open_hello = File::open("hello.txt");

    let root = match env::current_exe() {
        Ok(path) => path,
        Err(err) => panic!("failed to get current exe path: {err}"),
    };
    let root = root.as_path();
    println!("root={root:?}");

    File::create("hello.txt").expect("TODO: panic message");

    {
        #![allow(clippy::unwrap_used)]
        let file = File::open("hello.txt").unwrap();
        // Equivalent à :
        //
        // let file = match File::open("hello.txt") {
        //     Ok(file) => file,
        //     Err(err) => panic!("{err}"),
        // };
        // A eviter pour s'assurer de faire une gestion des erreurs.
    }

    let path = "not_existing_file.txt";
    let file = File::open(path).unwrap_or_else(|error| {
        if error.kind() == io::ErrorKind::NotFound {
            File::create(path).unwrap_or_else(|error| {
                panic!("Problem creating the file: {error:?}");
            })
        } else {
            panic!("Problem opening the file: {error:?}");
        }
    });
    // Equivalent à :
    // let file = match File::open(path) {
    //     Ok(file) => file,
    //     Err(err_f) => match err_f.kind() {
    //         ErrorKind::NotFound => match File::create("hello.txt") {
    //             Ok(new_file) => new_file,
    //             Err(err_c) => panic!("Problem creating the file: {err_c:?}"),
    //         },
    //         _ => {
    //             panic!("Problem opening the file: {err_f:?}");
    //         }
    //     },
    // };
    fs::remove_file(path).unwrap_or_else(|error| panic!("Problem deleting the file: {error:?}"));

    // question_mark(Outcome::FAIL).unwrap();
    question_mark(Outcome::FAIL).unwrap_or_else(|error| match error.kind() {
        io::ErrorKind::Unsupported => println!("Awaited 'Unsupported Error'"),
        _ => panic!("Unsupported Error kind: {error:?}"),
    });
}

enum Outcome {
    SUCCESS,
    FAIL,
}

fn gen_result(prediction: Outcome) -> Result<(), io::Error> {
    let fail = io::Error::new(
        io::ErrorKind::Unsupported,
        "gen_result : tried something that never works",
    );
    match prediction {
        Outcome::SUCCESS => Ok(()),
        Outcome::FAIL => Err(fail),
    }
}

fn question_mark(prediction: Outcome) -> Result<(), io::Error> {
    let r = gen_result(prediction)?;
    // Equivaut à :
    //
    // let r = match gen_result(prediction) {
    //     Ok(var) => var,
    //     Err(fail) => return Err(fail),
    // };

    // output :
    Ok(r)
}
