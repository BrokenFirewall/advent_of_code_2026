#[derive(Clone, Copy)]
pub enum Operazione {
    Somma(i128),
    Sottrazione(i128),
}

#[derive(Clone, Copy)]
pub enum Condizione {
    Minore(i128),
    Maggiore(i128),
}

pub struct Istruzione {
    pub operazione: Operazione,
    pub condizione: Option<Condizione>,
}

impl Istruzione {
    pub fn leggi(riga: &str) -> Result<Self, &'static str> {
        let parole: Vec<_> = riga.split_whitespace().collect();
        let (operazione, condizione) = match parole.as_slice() {
            ["acc", "=", "acc", "+", operando, condizione @ ..] => {
                (operando.parse().map(Operazione::Somma), condizione)
            }
            ["acc", "=", operando, "-", "acc", condizione @ ..] => {
                (operando.parse().map(Operazione::Sottrazione), condizione)
            }
            _ => return Err("istruzione non valida"),
        };
        let operazione = operazione.map_err(|_| "operando non valido")?;
        let condizione = match condizione {
            [] => None,
            ["if", "acc", confronto @ ("<" | ">"), soglia] => {
                let soglia = soglia.parse().map_err(|_| "soglia non valida")?;
                Some(if *confronto == "<" {
                    Condizione::Minore(soglia)
                } else {
                    Condizione::Maggiore(soglia)
                })
            }
            _ => return Err("condizione non valida"),
        };
        Ok(Self {
            operazione,
            condizione,
        })
    }
}
