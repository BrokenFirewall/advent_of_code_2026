use std::fs;

const COLORI: &[u8] = b"roygbv";

fn riordina_istruzioni(istruzioni: &str) -> (String, usize) {
    let mut frequenze = [0; COLORI.len()];
    for lettera in istruzioni.split_whitespace().flat_map(str::bytes) {
        let indice = COLORI
            .iter()
            .position(|&colore| colore == lettera)
            .unwrap_or_else(|| panic!("Lettera non valida: {}", char::from(lettera)));
        frequenze[indice] += 1;
    }

    let numero_istruzioni = frequenze.iter().sum();
    let mut riordinate = String::with_capacity(numero_istruzioni);
    let mut posizione = 0;
    let mut totale = 0;

    for _ in 0..numero_istruzioni {
        let spostamento = (1..=COLORI.len())
            .rev()
            .find(|&passi| frequenze[(posizione + passi) % COLORI.len()] > 0)
            .expect("Deve rimanere almeno una lettera");

        posizione = (posizione + spostamento) % COLORI.len();
        frequenze[posizione] -= 1;
        riordinate.push(char::from(COLORI[posizione]));
        totale += spostamento;
    }

    (riordinate, totale)
}

fn main() {
    let percorso = concat!(env!("CARGO_MANIFEST_DIR"), "/day_2/puzzle_1.txt");
    let istruzioni = fs::read_to_string(percorso).expect("Impossibile leggere day_2/puzzle_1.txt");
    let (_istruzioni_riordinate, totale) = riordina_istruzioni(&istruzioni);
    println!("{totale}");
}
