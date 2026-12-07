use std::fs;

fn conta_quadrati(mappa: &str) -> usize {
    let griglia: Vec<&[u8]> = mappa.lines().map(str::as_bytes).collect();

    let mut punti = Vec::new();
    for (riga, celle) in griglia.iter().enumerate() {
        for (colonna, &cella) in celle.iter().enumerate() {
            if cella == b'#' {
                punti.push((riga, colonna));
            }
        }
    }

    let mut totale = 0;
    for (indice, &(riga_a, colonna_a)) in punti.iter().enumerate() {
        for &(riga_b, colonna_b) in &punti[indice + 1..] {
            if riga_b <= riga_a || colonna_b <= colonna_a {
                continue;
            }

            let altezza = riga_b - riga_a;
            let larghezza = colonna_b - colonna_a;
            if altezza != larghezza {
                continue;
            }

            if griglia[riga_a].get(colonna_b) == Some(&b'#')
                && griglia[riga_b].get(colonna_a) == Some(&b'#')
            {
                totale += 1;
            }
        }
    }

    totale
}

fn main() {
    let percorso = concat!(env!("CARGO_MANIFEST_DIR"), "/day_3/puzzle_1.txt");

    let mappa = fs::read_to_string(percorso).expect("Impossibile leggere day_3/puzzle_1.txt");
    println!("{}", conta_quadrati(&mappa));
}
