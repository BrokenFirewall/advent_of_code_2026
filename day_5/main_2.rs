mod tasti;

use std::error::Error;
use std::fs;

const VALORE_MASSIMO: u128 = 9999;

fn somma_raggiungibili(input: &str) -> Result<u128, Box<dyn Error>> {
    let tasti = tasti::leggi_tasti(input)?;
    let mut raggiunti = [false; VALORE_MASSIMO as usize + 1];
    raggiunti[0] = true;
    let mut da_esplorare = vec![0];
    let mut somma = 0;

    while let Some(valore) = da_esplorare.pop() {
        for tasto in &tasti {
            let Some(risultato) = tasto
                .premi(valore)
                .filter(|&numero| numero <= VALORE_MASSIMO)
            else {
                // Il display resta sul valore corrente, già raggiunto.
                continue;
            };
            let raggiunto = &mut raggiunti[risultato as usize];
            if !*raggiunto {
                *raggiunto = true;
                somma += risultato;
                da_esplorare.push(risultato);
            }
        }
    }

    Ok(somma)
}

fn main() -> Result<(), Box<dyn Error>> {
    let percorso = concat!(env!("CARGO_MANIFEST_DIR"), "/day_5/puzzle_1.txt");
    let input = fs::read_to_string(percorso)?;
    println!("{}", somma_raggiungibili(&input)?);
    Ok(())
}
