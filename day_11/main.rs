mod istruzione;

use istruzione::{Condizione, Istruzione, Operazione};

fn esegui_istruzione(riga: &str, accumulatore: i128) -> Result<i128, &'static str> {
    let istruzione = Istruzione::leggi(riga)?;
    let esegui = match istruzione.condizione {
        None => true,
        Some(Condizione::Minore(soglia)) => accumulatore < soglia,
        Some(Condizione::Maggiore(soglia)) => accumulatore > soglia,
    };
    if !esegui {
        return Ok(accumulatore);
    }

    let risultato = match istruzione.operazione {
        Operazione::Somma(operando) => accumulatore.checked_add(operando),
        Operazione::Sottrazione(operando) => operando.checked_sub(accumulatore),
    };
    risultato.ok_or("risultato fuori dall'intervallo di i128")
}

fn risolvi(input: &str, mut accumulatore: i128) -> Result<i128, String> {
    for (indice, riga) in input.lines().enumerate() {
        if !riga.trim().is_empty() {
            accumulatore = esegui_istruzione(riga, accumulatore)
                .map_err(|errore| format!("Riga {}: {errore}", indice + 1))?;
        }
    }
    Ok(accumulatore)
}

fn main() -> Result<(), String> {
    let posizione = risolvi(include_str!("puzzle_1.txt"), 2026)?;
    println!("{posizione}");
    Ok(())
}
