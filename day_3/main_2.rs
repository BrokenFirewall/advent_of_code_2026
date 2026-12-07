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
            if colonna_b <= colonna_a {
                continue;
            }
            let delta_riga = riga_b - riga_a;
            let delta_colonna = colonna_b - colonna_a;

            let riga_c = riga_a + delta_colonna;
            let riga_d = riga_b + delta_colonna;

            if riga_d >= griglia.len() || delta_riga > colonna_a {
                continue;
            }
            let colonna_c = colonna_a - delta_riga;
            let colonna_d = colonna_b - delta_riga;

            if griglia[riga_c].get(colonna_c) == Some(&b'#')
                && griglia[riga_d].get(colonna_d) == Some(&b'#')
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
