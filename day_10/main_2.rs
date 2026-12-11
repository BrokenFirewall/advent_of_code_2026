//! Una regione può contenere più aree separate dai cristalli. Prima calcoliamo
//! come si muovono i robot in ciascuna area. Poi cerchiamo con A* una sequenza
//! di istruzioni comune a tutte le aree.
//!
//! Per seguire l'esecuzione, parti da `main` e poi leggi `risolvi`.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};

// Ogni coppia indica la variazione di riga e colonna. Gli indici di questo
// array rappresentano le istruzioni su, giù, sinistra e destra.
const DIREZIONI: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

// Limita solo la memoria delle tabelle per coppie. Le distanze delle singole
// aree restano sempre disponibili per guidare la ricerca.
const LIMITE_STATI_COPPIE: usize = 2_000_000;

struct Area {
    // Uno stato descrive le posizioni di tutti i robot nell'area. Per ogni
    // stato salviamo l'indice dello stato ottenuto con ciascuna istruzione.
    passaggi: Vec<[usize; 4]>,
    // Qui ogni robot dell'area occupa un rifugio distinto.
    obiettivi: Vec<usize>,
}

fn applica_istruzione(
    posizioni: &[usize],
    passaggi: &[[usize; 4]],
    direzione: usize,
) -> Vec<usize> {
    let mut nuove = posizioni.to_vec();
    let mut occupate: HashSet<_> = posizioni.iter().copied().collect();

    // Gli indici delle celle seguono l'ordine di lettura. Verso il basso o
    // destra, i robot davanti hanno indici maggiori. Esaminiamo prima la testa
    // della fila, così un robot può avanzare se quello davanti libera la cella.
    if matches!(DIREZIONI[direzione], (1, 0) | (0, 1)) {
        nuove.reverse();
    }
    for posizione in &mut nuove {
        let arrivo = passaggi[*posizione][direzione];
        // `insert` restituisce `false` se la cella è già occupata. Un cristallo
        // lascia `arrivo` uguale alla posizione attuale, quindi il robot resta fermo.
        if occupate.insert(arrivo) {
            occupate.remove(posizione);
            *posizione = arrivo;
        }
    }
    // I robot sono intercambiabili. Ordinare le celle fa sì che due stati
    // con le stesse celle occupate abbiano la stessa chiave nella `HashMap`.
    nuove.sort_unstable();
    nuove
}

impl Area {
    fn nuova(iniziale: Vec<usize>, rifugi: &[bool], passaggi_celle: &[[usize; 4]]) -> Self {
        let mut stati = vec![iniziale.clone()];
        let mut indici = HashMap::from([(iniziale, 0)]);
        let mut passaggi = Vec::new();
        let mut obiettivi = Vec::new();

        // La visita parte dallo stato 0. Ogni stato appena scoperto viene
        // aggiunto in fondo a `stati` e sarà elaborato in un giro successivo.
        while passaggi.len() < stati.len() {
            let indice = passaggi.len();
            let posizioni = &stati[indice];
            if posizioni.iter().all(|&cella| rifugi[cella]) {
                obiettivi.push(indice);
            }
            let prossimi: [_; 4] = std::array::from_fn(|direzione| {
                applica_istruzione(posizioni, passaggi_celle, direzione)
            });
            // Il controllo sui rifugi registra un obiettivo, ma calcoliamo
            // comunque tutte le uscite. Un robot nel rifugio può ancora muoversi.
            passaggi.push(prossimi.map(|prossimo| {
                *indici.entry(prossimo).or_insert_with_key(|posizioni| {
                    let indice = stati.len();
                    stati.push(posizioni.clone());
                    indice
                })
            }));
        }
        Self {
            passaggi,
            obiettivi,
        }
    }

    fn predecessori(&self) -> Vec<[Vec<usize>; 4]> {
        // Per ogni stato di arrivo e ogni istruzione, elenchiamo gli stati
        // di partenza che portano lì. Possono essere più di uno perché un
        // robot può arrivare muovendosi oppure rimanendo fermo davanti a un muro.
        let mut inversi = vec![std::array::from_fn(|_| Vec::new()); self.passaggi.len()];
        for (prima, passaggi) in self.passaggi.iter().enumerate() {
            for (direzione, &dopo) in passaggi.iter().enumerate() {
                inversi[dopo][direzione].push(prima);
            }
        }
        inversi
    }
}

fn leggi_aree(righe: &[&str]) -> Result<Vec<Area>, &'static str> {
    let mut mappa = Vec::new();
    let mut celle = Vec::new();
    for (riga, testo) in righe.iter().enumerate() {
        let mut indici_riga = Vec::with_capacity(testo.len());
        for (colonna, simbolo) in testo.bytes().enumerate() {
            match simbolo {
                b'#' => indici_riga.push(None),
                b'.' | b'@' | b'S' => {
                    indici_riga.push(Some(celle.len()));
                    celle.push((riga, colonna, simbolo));
                }
                _ => return Err("simbolo non valido nella mappa"),
            }
        }
        mappa.push(indici_riga);
    }

    let passaggi: Vec<_> = celle
        .iter()
        .enumerate()
        .map(|(indice, &(riga, colonna, _))| {
            let vicino = |dr, dc| {
                // `?` restituisce `None` se usciamo dalla mappa. `get` copre
                // anche il caso in cui la riga vicina abbia meno colonne.
                let r = riga.checked_add_signed(dr)?;
                let c = colonna.checked_add_signed(dc)?;
                mappa.get(r)?.get(c).copied().flatten()
            };
            DIREZIONI.map(|(dr, dc)| vicino(dr, dc).unwrap_or(indice))
        })
        .collect();

    let mut visitate = vec![false; celle.len()];
    let mut indici_locali = vec![0; celle.len()];
    let mut aree = Vec::new();
    for (partenza, &(_, _, simbolo)) in celle.iter().enumerate() {
        if simbolo != b'@' || visitate[partenza] {
            continue;
        }
        // Troviamo tutte le celle raggiungibili dal robot ignorando gli altri
        // robot. Ripartiamo solo da un robot che appartiene a un'area nuova.
        let mut coda = VecDeque::from([partenza]);
        let mut area = Vec::new();
        visitate[partenza] = true;
        while let Some(cella) = coda.pop_front() {
            area.push(cella);
            for &vicino in &passaggi[cella] {
                if !visitate[vicino] {
                    visitate[vicino] = true;
                    coda.push_back(vicino);
                }
            }
        }

        area.sort_unstable();
        let mut iniziali = Vec::new();
        let mut rifugi = Vec::new();
        for (locale, &globale) in area.iter().enumerate() {
            indici_locali[globale] = locale;
            let simbolo = celle[globale].2;
            if simbolo == b'@' {
                iniziali.push(locale);
            }
            rifugi.push(simbolo == b'S');
        }
        if iniziali.len() > rifugi.iter().filter(|&&rifugio| rifugio).count() {
            return Err("un'area ha meno rifugi che robot");
        }
        // Da questo punto ogni area usa solo i propri indici di cella.
        let passaggi_celle: Vec<_> = area
            .iter()
            .map(|&cella| passaggi[cella].map(|vicino| indici_locali[vicino]))
            .collect();
        aree.push(Area::nuova(iniziali, &rifugi, &passaggi_celle));
    }
    Ok(aree)
}

fn distanze_inverse(
    numero_stati: usize,
    obiettivi: impl IntoIterator<Item = usize>,
    mut aggiungi_predecessori: impl FnMut(usize, &mut Vec<usize>),
) -> Vec<usize> {
    // Una ricerca in ampiezza a ritroso parte da tutti gli obiettivi.
    // Procede per livelli, quindi la prima visita registra la distanza minima.
    let mut distanze = vec![usize::MAX; numero_stati];
    let mut coda = VecDeque::new();
    for obiettivo in obiettivi {
        distanze[obiettivo] = 0;
        coda.push_back(obiettivo);
    }
    let mut precedenti = Vec::new();
    while let Some(stato) = coda.pop_front() {
        precedenti.clear();
        aggiungi_predecessori(stato, &mut precedenti);
        for &precedente in &precedenti {
            if distanze[precedente] == usize::MAX {
                distanze[precedente] = distanze[stato] + 1;
                coda.push_back(precedente);
            }
        }
    }
    distanze
}

struct DistanzeCoppia {
    prima: usize,
    seconda: usize,
    stati_seconda: usize,
    valori: Vec<usize>,
}

struct Euristica {
    singole: Vec<Vec<usize>>,
    coppie: Vec<DistanzeCoppia>,
}

impl Euristica {
    fn nuova(aree: &[Area]) -> Self {
        let inversi: Vec<_> = aree.iter().map(Area::predecessori).collect();
        let singole = aree
            .iter()
            .zip(&inversi)
            .map(|(area, inversi)| {
                distanze_inverse(
                    inversi.len(),
                    area.obiettivi.iter().copied(),
                    |stato, precedenti| {
                        for per_direzione in &inversi[stato] {
                            precedenti.extend_from_slice(per_direzione);
                        }
                    },
                )
            })
            .collect();

        let mut spazio = LIMITE_STATI_COPPIE;
        let mut coppie = Vec::new();
        for (prima, sinistra) in inversi.iter().enumerate() {
            for (seconda, destra) in inversi.iter().enumerate().skip(prima + 1) {
                let stati_seconda = destra.len();
                if sinistra.len() > spazio / stati_seconda {
                    continue;
                }
                let numero_stati = sinistra.len() * stati_seconda;
                spazio -= numero_stati;

                // Codifichiamo la coppia (a, b) con `a * stati_seconda + b`.
                // Divisione intera e resto permettono di recuperare a e b.
                let obiettivi = aree[prima].obiettivi.iter().flat_map(|&a| {
                    aree[seconda]
                        .obiettivi
                        .iter()
                        .map(move |&b| a * stati_seconda + b)
                });
                let valori = distanze_inverse(numero_stati, obiettivi, |stato, precedenti| {
                    let a = stato / stati_seconda;
                    let b = stato % stati_seconda;
                    // Ogni predecessore della coppia deve rispondere alla
                    // stessa istruzione in entrambe le aree.
                    for (prima, seconda) in sinistra[a].iter().zip(&destra[b]) {
                        for &x in prima {
                            precedenti.extend(seconda.iter().map(|&y| x * stati_seconda + y));
                        }
                    }
                });
                coppie.push(DistanzeCoppia {
                    prima,
                    seconda,
                    stati_seconda,
                    valori,
                });
            }
        }
        Self { singole, coppie }
    }

    fn stima(&self, stato: &[usize]) -> usize {
        // Le istruzioni si applicano in parallelo. Prendiamo il massimo dei
        // minimi parziali, perché ogni soluzione deve soddisfare ciascuna area
        // e ciascuna coppia. Questo valore non supera mai il minimo globale.
        let singole = self
            .singole
            .iter()
            .zip(stato)
            .map(|(distanze, &indice)| distanze[indice]);
        let coppie = self.coppie.iter().map(|coppia| {
            let indice = stato[coppia.prima] * coppia.stati_seconda + stato[coppia.seconda];
            coppia.valori[indice]
        });
        singole.chain(coppie).max().unwrap_or(0)
    }
}

fn minimo_broadcast(aree: &[Area]) -> Option<usize> {
    let euristica = Euristica::nuova(aree);
    let iniziale = vec![0; aree.len()];
    let stima = euristica.stima(&iniziale);
    if stima == usize::MAX {
        return None;
    }
    // A* usa come priorità le istruzioni già inviate più il limite inferiore
    // per quelle rimanenti. `Reverse` fa estrarre prima la priorità più piccola.
    let mut coda = BinaryHeap::from([(Reverse(stima), 0, iniziale.clone())]);
    let mut migliori = HashMap::from([(iniziale, 0)]);
    while let Some((Reverse(priorita), passi, stato)) = coda.pop() {
        if migliori[&stato] != passi {
            continue; // Nel frattempo abbiamo trovato un cammino più breve per lo stato.
        }
        // Se la stima è zero, ogni area è già in uno stato obiettivo. La coda
        // estrae prima le priorità più piccole, quindi qui `passi` è il minimo.
        if priorita == passi {
            return Some(passi);
        }
        for direzione in 0..DIREZIONI.len() {
            let prossimo: Vec<_> = aree
                .iter()
                .zip(&stato)
                .map(|(area, &indice)| area.passaggi[indice][direzione])
                .collect();
            let costo = passi + 1;
            if migliori.get(&prossimo).is_some_and(|&noto| noto <= costo) {
                continue;
            }
            let stima = euristica.stima(&prossimo);
            if stima != usize::MAX {
                migliori.insert(prossimo.clone(), costo);
                coda.push((Reverse(costo + stima), costo, prossimo));
            }
        }
    }
    None
}

fn risolvi(input: &str) -> Result<(Vec<usize>, u128), String> {
    let righe: Vec<_> = input.lines().collect();
    let regioni = righe
        .split(|riga| riga.trim().is_empty())
        .filter(|regione| !regione.is_empty());
    let mut minimi = Vec::new();
    let mut prodotto = 1_u128;

    for (indice, regione) in regioni.enumerate() {
        let aree =
            leggi_aree(regione).map_err(|errore| format!("Regione {}: {errore}", indice + 1))?;
        let minimo = minimo_broadcast(&aree).ok_or_else(|| {
            format!(
                "Regione {}: nessuna sequenza broadcast porta tutti i robot nei rifugi",
                indice + 1
            )
        })?;
        prodotto = prodotto
            .checked_mul(minimo as u128)
            .ok_or("il prodotto supera il limite di u128")?;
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
