use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;

fn main() {
    let percorso = concat!(env!("CARGO_MANIFEST_DIR"), "/day_1/puzzle_1.txt");
    let testo = fs::read_to_string(percorso).expect("Impossibile leggere puzzle_1.txt");
    let mut frequenze: HashMap<i32, usize> = HashMap::new();

    for parola in testo.split_whitespace() {
        let valore = parola.parse::<i32>().expect("Trovato un intero non valido");
        let contatore = frequenze.entry(valore).or_insert(0);

        *contatore += 1;
    }

    let mut classifica: Vec<_> = frequenze.into_iter().collect();
    classifica.sort_unstable_by_key(|(valore, frequenza)| (Reverse(*frequenza), *valore));

    let primi_tre = classifica
        .get(..3)
        .expect("Servono almeno tre valori distinti");

    let ultimi_tre = &classifica[classifica.len() - 3..];

    let mut prodotto_primi: i128 = 1;
    for (valore, frequenza) in primi_tre {
        prodotto_primi *= i128::from(*valore);
        println!("{valore} compare {frequenza} volte.");
    }

    let mut prodotto_ultimi: i128 = 1;
    for (valore, frequenza) in ultimi_tre {
        prodotto_ultimi *= i128::from(*valore);
        println!("{valore} compare {frequenza} volte.");
    }

    println!("Prodotto primi 3 = {prodotto_primi}");
    println!("Prodotto ultimi 3 = {prodotto_ultimi}");
}
