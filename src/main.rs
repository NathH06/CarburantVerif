use carburant_lib::{self, CarburantStruct};
use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Update,
    Search {
        #[arg(long)]
        city: Option<String>,
        #[arg(long)]
        postal_code: Option<String>,
        #[arg(long)]
        address: Option<String>,
    },
    Version,
    Author {
        #[arg(long)]
        data: bool,
        #[arg(long)]
        lib: bool,
    },
    Get {
        #[arg(long)]
        lower_price: String,
        #[arg(long)]
        city: Option<String>,
        #[arg(long)]
        postal_code: Option<String>,
        #[arg(long)]
        address: Option<String>,
    },
    Infos,
    List,
}

fn update() {
    println!("Mise à jour des données en cours...");
    match carburant_lib::update_data(){
        Result::Ok(ret) => {
            println!("Mise à jour terminée.");
            ret
        },
        Result::Err(e) => eprintln!("{}", e),
    }
}

fn search(city: Option<String>, postal_code: Option<String>, address: Option<String>) {
    let result = match (city, postal_code, address) {
        (Some(cit), _, _) => carburant_lib::search_by_city(&cit),
        (_, Some(cp), _) => carburant_lib::search_by_postal_code(&cp),
        (_, _, Some(addr)) => carburant_lib::search_by_adresse(&addr),
        (None, None, None) => {return;},
    };

    match result {
        Result::Ok(stations) => {for station in stations {println!("Station {}: {:#?} \n", station.id, station)}},
        Result::Err(e) => eprintln!("{}", e),
    };
}

fn version() {
    println!("La version actuelle de ce programme est : {}", env!("CARGO_PKG_VERSION"));
}

fn author(data: bool, lib: bool) {
    if data {
        println!("L'auteur des données utilisés est : {}", carburant_lib::get_data_author());
    }
    else if lib {
        println!("L'auteur de la librairie des carburants est : {}", carburant_lib::get_lib_author());
    }
    else {
        println!("L'auteur de ce programme est : {}", env!("CARGO_PKG_AUTHORS"));
    }
}

fn get(lower_price: String, city: Option<String>, postal_code: Option<String>, address: Option<String>) {
    let (flag, query, result) = match (city.as_deref(), postal_code.as_deref(), address.as_deref()) {
        (Some(cit), _, _) => ("--city", cit, carburant_lib::search_by_city(cit)),
        (_, Some(cp), _) => ("--postal-code", cp, carburant_lib::search_by_postal_code(cp)),
        (_, _, Some(addr)) => ("--address", addr, carburant_lib::search_by_adresse(addr)),
        (None, None, None) => {return;},
    };

    let station: CarburantStruct = match result {
        Result::Ok(stations) => {
            let Some(ret) = carburant_lib::get_lower_price(&stations, &lower_price) else{
                println!("Aucun résultats possibles.");
                return;
            };
            ret
        }
        Result::Err(e) => {
            eprint!("{}", e);
            return;
        },
    };

    println!("Informations pour la station la moins chère selon le paramètre {} {} :", flag, query);
    println!("Ville: {}  |  Adresse: {}  |  Prix {}: {}€", station.ville, station.adresse, station.type_name, station.prix);
}


fn infos() {
    println!("Commande bientôt disponible.");
}

fn list() {
    let list_res = carburant_lib::get_city_list();

    match list_res {
        Result::Ok(cities) => {
            for (i, city) in cities.iter().enumerate() {
                println!("Ville {} : {}", i, city);
            };
        }
        Result::Err(e) => eprintln!("{}", e),
    }
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Update => update(),
        Commands::Search { city, postal_code, address } => search(city, postal_code, address),
        Commands::Version => version(),
        Commands::Author { data, lib } => author(data, lib),
        Commands::Get { lower_price, city, postal_code, address } => get(lower_price, city, postal_code, address),
        Commands::Infos => infos(),
        Commands::List => list(),
    }
}