mod istruzione;

use istruzione::{Condizione, Istruzione, Operazione};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Intervallo {
    inizio: i128,
    fine: i128,
}

impl Intervallo {
    fn interseca(self, inizio: i128, fine: i128) -> Option<Self> {
        let inizio = self.inizio.max(inizio);
        let fine = self.fine.min(fine);
        (inizio <= fine).then_some(Self { inizio, fine })
    }

    fn inverti(self, operazione: Operazione) -> Result<Self, &'static str> {
        let (inizio, fine) = match operazione {
            Operazione::Somma(operando) => (
                self.inizio.checked_sub(operando),
                self.fine.checked_sub(operando),
            ),
            Operazione::Sottrazione(operando) => (
                operando.checked_sub(self.fine),
                operando.checked_sub(self.inizio),
            ),
        };
        let errore = "estremo dell'intervallo fuori dai limiti di i128";
        Ok(Self {
            inizio: inizio.ok_or(errore)?,
            fine: fine.ok_or(errore)?,
        })
    }
}

fn precedenti(
    intervalli: &[Intervallo],
    istruzione: &Istruzione,
) -> Result<Vec<Intervallo>, &'static str> {
    let mut candidati = Vec::new();
    for &intervallo in intervalli {
        // Il ramo eseguito usa l'inversa, quello saltato lascia il valore intatto.
        match istruzione.condizione {
            None => candidati.push(intervallo.inverti(istruzione.operazione)?),
            Some(Condizione::Minore(soglia)) => {
                candidati.extend(intervallo.interseca(soglia, i128::MAX));
                if let Some(massimo) = soglia.checked_sub(1) {
                    let inverso = intervallo.inverti(istruzione.operazione)?;
                    candidati.extend(inverso.interseca(i128::MIN, massimo));
                }
            }
            Some(Condizione::Maggiore(soglia)) => {
                candidati.extend(intervallo.interseca(i128::MIN, soglia));
                if let Some(minimo) = soglia.checked_add(1) {
                    let inverso = intervallo.inverti(istruzione.operazione)?;
                    candidati.extend(inverso.interseca(minimo, i128::MAX));
                }
            }
        }
    }

    candidati.sort_unstable();
    let mut uniti: Vec<Intervallo> = Vec::new();
    for intervallo in candidati {
        if let Some(ultimo) = uniti.last_mut() {
            if intervallo.inizio <= ultimo.fine.saturating_add(1) {
                ultimo.fine = ultimo.fine.max(intervallo.fine);
                continue;
            }
        }
        uniti.push(intervallo);
    }
    Ok(uniti)
}

fn trova_posizioni(input: &str, articolo: i128) -> Result<Vec<Intervallo>, String> {
    let mut intervalli = vec![Intervallo {
        inizio: articolo,
        fine: articolo,
    }];
    let righe: Vec<_> = input.lines().collect();
    for (indice, riga) in righe.into_iter().enumerate().rev() {
        if !riga.trim().is_empty() {
            intervalli = Istruzione::leggi(riga)
                .and_then(|istruzione| precedenti(&intervalli, &istruzione))
                .map_err(|errore| format!("Riga {}: {errore}", indice + 1))?;
        }
    }
    Ok(intervalli)
}

fn main() -> Result<(), String> {
    let posizioni = trova_posizioni(include_str!("puzzle_1.txt"), 2026)?;
    let totale = posizioni
        .iter()
        .try_fold(0_u128, |totale, intervallo| {
            let lunghezza = intervallo.fine.abs_diff(intervallo.inizio).checked_add(1)?;
            totale.checked_add(lunghezza)
        })
        .ok_or("il conteggio supera il limite di u128")?;
    println!("{totale}");
    Ok(())
}
