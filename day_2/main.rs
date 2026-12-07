use std::fs;

fn conta_spostamenti(istruzioni: &str) -> usize {
    let colori = b"roygbv";
    let mut posizione = 0;
    let mut totale = 0;

    for lettera in istruzioni.split_whitespace().flat_map(str::bytes) {
        let arrivo = colori
            .iter()
            .position(|&colore| colore == lettera)
            .unwrap_or_else(|| panic!("Lettera non valida: {}", char::from(lettera)));

        totale += if arrivo > posizione {
            arrivo - posizione
        } else {
            colori.len() - posizione + arrivo
        };
        posizione = arrivo;
    }

    totale
}

fn main() {
    let percorso = concat!(env!("CARGO_MANIFEST_DIR"), "/day_2/puzzle_1.txt");
    let istruzioni = fs::read_to_string(percorso).expect("Impossibile leggere day_2/puzzle_1.txt");
    println!("{}", conta_spostamenti(&istruzioni));
}
