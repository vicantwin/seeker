use std::{fs, time};

use wordsearch::Wordsearch;

fn main() -> anyhow::Result<()> {
    let start = time::Instant::now();
    let timer = time::Instant::now();

    let contents = fs::read_to_string("assets/40.txt")?;
    // println!("{contents}");

    let duration = timer.elapsed();

    println!("Got contents by {duration:.2?}");

    let timer = time::Instant::now();
    let mut wordsearch = Wordsearch::new(contents);
    let duration = timer.elapsed();

    println!("Setup wordsearch by {duration:.2?}");

    let timer = time::Instant::now();
    wordsearch.gen_letter_index();
    let duration = timer.elapsed();

    println!("Generated letter indices by {duration:.2?}");

    for word_string in [
        "ANNA", "CIVIC", "DEED", "DEIFIED", "KAYAK", "LEVEL", "MADAM", "MINIM", "NOON", "OTTO",
        "PEEP", "RADAR", "REDDER", "REFER", "REVIVER", "ROTOR", "SAGAS", "SEES", "SOLOS", "TENET",
        "TOOT",
    ] {
        let timer = time::Instant::now();
        let word = wordsearch.search(word_string);
        let duration = timer.elapsed();

        println!("Searched for word by {duration:.2?}");

        if let Some(word) = word {
            let row = (word.start_index / wordsearch.width) + 1;
            let col = (word.start_index % wordsearch.width) + 1;
            println!("{word_string}: ({row}, {col}), {:?}\n", word.direction);
        } else {
            println!("Couldn't find {word_string} \n")
        }
    }

    println!("Finished by {:.2?}", start.elapsed());

    Ok(())
}
