use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let input = std::fs::read_to_string("artikel.csv")?;
    let mut artikel_list: Vec<Artikel> = Vec::new();

    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(b';')
        .from_reader(input.as_bytes());

    while let Some(result) = rdr.records().next() {
        let record = result?;
        let temp_sortiment = record[7].to_string();
        if temp_sortiment != "130"
            && temp_sortiment != "140"
            && temp_sortiment != "178"
            && temp_sortiment != "118"
            && temp_sortiment != "001"
        {
            continue;
        }

        artikel_list.push(Artikel {
            ean: record[3].to_string(),
            sortiment: record[7].to_string(),
            geschaeftsart: record[8].to_string(),
            bezeichnung: record[13].to_string(),
            preis_einheit_ek: parse_decimal(&record[63]).unwrap_or(1.0),
            ek: parse_decimal(&record[64]).unwrap_or_default(),
            preis_einheit_vk: parse_decimal(&record[111]).unwrap_or(1.0),
            vk: parse_decimal(&record[113]).unwrap_or_default(),
            faktor: 0.0,
        });
    }

    // Calculate the factor for each article
    for artikel in &mut artikel_list {
        if artikel.ek != 0.0 {
            artikel.faktor =
                (artikel.vk / artikel.preis_einheit_vk) / (artikel.ek / artikel.preis_einheit_ek);
        }
    }

    // artikel_list.sort_by(|a, b| b.faktor.partial_cmp(&a.faktor).unwrap());
    artikel_list.sort_by(|a, b| b.vk.partial_cmp(&a.vk).unwrap());

    for (index, artikel) in artikel_list.iter().enumerate() {
        if index < 100 {
            println!("{}: {:?}", index, artikel);
        }
    }

    println!("Total articles: {}", artikel_list.len());

    Ok(())
}

fn parse_decimal(value: &str) -> Result<f64, Box<dyn Error>> {
    Ok(value
        .trim()
        .replace('.', "")
        .replace(',', ".")
        .parse::<f64>()?)
}

#[derive(Debug)]
struct Artikel {
    ean: String,
    sortiment: String,
    geschaeftsart: String,
    bezeichnung: String,
    preis_einheit_ek: f64,
    ek: f64,
    preis_einheit_vk: f64,
    vk: f64,
    faktor: f64,
}
