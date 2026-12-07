mod tasti;

use std::collections::HashSet;
use std::error::Error;
use std::fs;

fn somma_raggiungibili(input: &str) -> Result<u128, Box<dyn Error>> {
    let tasti = tasti::leggi_tasti(input)?;
    let mut raggiunti = HashSet::from([0]);
    let mut nuovi = vec![0];

    for _ in 0..3 {
        let mut prossimi = Vec::new();
        for valore in nuovi {
            for tasto in &tasti {
                let risultato = tasto
                    .premi(valore)
                    .ok_or_else(|| format!("Risultato troppo grande a partire da {valore}"))?;
                if raggiunti.insert(risultato) {
                    prossimi.push(risultato);
                }
            }
        }
        nuovi = prossimi;
    }

    raggiunti
        .into_iter()
        .try_fold(0, u128::checked_add)
        .ok_or_else(|| "Somma troppo grande".into())
}

fn main() -> Result<(), Box<dyn Error>> {
    let percorso = concat!(env!("CARGO_MANIFEST_DIR"), "/day_5/puzzle_1.txt");
    let input = fs::read_to_string(percorso)?;
    println!("{}", somma_raggiungibili(&input)?);
    Ok(())
}
