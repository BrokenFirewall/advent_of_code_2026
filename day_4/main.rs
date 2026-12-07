use std::fs;

fn istruzioni_minime(codice: &[u8]) -> usize {
    'lunghezze: for lunghezza in 1..codice.len() {
        let mut sequenza = vec![b'?'; lunghezza];

        for (posizione, &colore) in codice.iter().enumerate() {
            if colore == b'?' {
                continue;
            }

            let indice = posizione % lunghezza;
            if sequenza[indice] != b'?' && sequenza[indice] != colore {
                continue 'lunghezze;
            }
            sequenza[indice] = colore;
        }

        return lunghezza;
    }

    codice.len()
}

fn main() {
    let percorso = concat!(env!("CARGO_MANIFEST_DIR"), "/day_4/puzzle_2.txt");
    let input = fs::read_to_string(percorso).expect("Impossibile leggere day_4/puzzle_2.txt");
    let totale: usize = input
        .lines()
        .map(|riga| istruzioni_minime(riga.as_bytes()))
        .sum();
    println!("totale: {totale}");
}
