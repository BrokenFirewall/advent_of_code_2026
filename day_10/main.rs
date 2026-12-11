use std::collections::VecDeque;

struct Arco {
    destinazione: usize,
    inverso: usize,
    capacita: usize,
    costo: i64,
}

fn aggiungi_arco(grafo: &mut [Vec<Arco>], da: usize, a: usize, capacita: usize, costo: i64) {
    let diretto = grafo[da].len();
    let inverso = grafo[a].len();
    grafo[da].push(Arco {
        destinazione: a,
        inverso,
        capacita,
        costo,
    });
    grafo[a].push(Arco {
        destinazione: da,
        inverso: diretto,
        capacita: 0,
        costo: -costo,
    });
}

fn costo_minimo(
    grafo: &mut [Vec<Arco>],
    sorgente: usize,
    pozzo: usize,
    robot: usize,
) -> Option<i64> {
    let mut costo_totale = 0;
    for _ in 0..robot {
        let mut distanze = vec![i64::MAX; grafo.len()];
        let mut predecessori = vec![None; grafo.len()];
        let mut in_coda = vec![false; grafo.len()];
        let mut coda = VecDeque::from([sorgente]);
        distanze[sorgente] = 0;
        in_coda[sorgente] = true;

        while let Some(da) = coda.pop_front() {
            in_coda[da] = false;
            for (indice, arco) in grafo[da].iter().enumerate() {
                if arco.capacita == 0 {
                    continue;
                }
                let a = arco.destinazione;
                let distanza = distanze[da] + arco.costo;
                if distanza < distanze[a] {
                    distanze[a] = distanza;
                    predecessori[a] = Some((da, indice));
                    if !in_coda[a] {
                        coda.push_back(a);
                        in_coda[a] = true;
                    }
                }
            }
        }

        let mut a = pozzo;
        while a != sorgente {
            let (da, indice) = predecessori[a]?;
            let inverso = grafo[da][indice].inverso;
            grafo[da][indice].capacita -= 1;
            grafo[a][inverso].capacita += 1;
            a = da;
        }
        costo_totale += distanze[pozzo];
    }
    Some(costo_totale)
}

fn minimo_regione(righe: &[&str]) -> Result<i64, &'static str> {
    let robot = righe
        .iter()
        .flat_map(|riga| riga.bytes())
        .filter(|&cella| cella == b'@')
        .count();
    let (sorgente, pozzo) = (0, 1);
    let mut grafo = vec![Vec::new(), Vec::new()];
    let mut riga_sopra = Vec::new();

    for riga in righe {
        let mut nodi = Vec::with_capacity(riga.len());
        for (colonna, cella) in riga.bytes().enumerate() {
            match cella {
                b'#' => {
                    nodi.push(None);
                    continue;
                }
                b'.' | b'@' | b'S' => {}
                _ => return Err("simbolo non valido nella mappa"),
            }

            let nodo = grafo.len();
            grafo.push(Vec::new());
            if cella == b'@' {
                aggiungi_arco(&mut grafo, sorgente, nodo, 1, 0);
            }
            if cella == b'S' {
                aggiungi_arco(&mut grafo, nodo, pozzo, 1, 0);
            }

            let sinistra = nodi.last().copied().flatten();
            let sopra = riga_sopra.get(colonna).copied().flatten();
            for vicino in [sinistra, sopra].into_iter().flatten() {
                aggiungi_arco(&mut grafo, nodo, vicino, robot, 1);
                aggiungi_arco(&mut grafo, vicino, nodo, robot, 1);
            }
            nodi.push(Some(nodo));
        }
        riga_sopra = nodi;
    }

    costo_minimo(&mut grafo, sorgente, pozzo, robot)
        .ok_or("non tutti i robot possono raggiungere rifugi distinti")
}

fn risolvi(input: &str) -> Result<(Vec<i64>, i128), String> {
    let righe: Vec<_> = input.lines().collect();
    let regioni = righe
        .split(|riga| riga.trim().is_empty())
        .filter(|regione| !regione.is_empty());
    let mut minimi = Vec::new();
    let mut prodotto = 1_i128;

    for (indice, regione) in regioni.enumerate() {
        let minimo = minimo_regione(regione)
            .map_err(|errore| format!("Regione {}: {errore}", indice + 1))?;
        prodotto = prodotto
            .checked_mul(i128::from(minimo))
            .ok_or("il prodotto supera il limite di i128")?;
        minimi.push(minimo);
    }
    if minimi.is_empty() {
        return Err("l'input non contiene regioni".into());
    }
    Ok((minimi, prodotto))
}

fn main() -> Result<(), String> {
    let (minimi, prodotto) = risolvi(include_str!("puzzle_1.txt"))?;
    for (indice, minimo) in minimi.into_iter().enumerate() {
        println!("Regione {}: {minimo}", indice + 1);
    }
    println!("Prodotto: {prodotto}");
    Ok(())
}
