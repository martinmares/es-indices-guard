#![allow(dead_code)]

mod conf;
mod es_client;
mod models;
mod utils;

use clap::{command, value_parser, Arg};
use log::{error, info};
use std::path::PathBuf;
// use env_logger::Env;
use twelf::Layer;

#[tokio::main]
async fn main() {
    env_logger::init();
    let matches = command!()
        .arg(
            Arg::new("config")
                .short('c')
                .long("config")
                .help("Sets a config file")
                .value_parser(value_parser!(PathBuf))
                .required(true),
        )
        .get_matches();

    info!("Application started!");

    let config_path = if let Some(value) = matches.get_one::<PathBuf>("config") {
        value.to_owned()
    } else {
        panic!("config path must be set!")
    };

    info!("Args config_path={:?}", config_path);

    // let config = if let Ok(value) = conf::Config::with_layers(&[Layer::Yaml(config_path.clone())]) {
    //     value
    // } else {
    //     panic!("Failed to load config file with name {:?}!", config_path)
    // };

    let config: conf::Config;

    match conf::Config::with_layers(&[Layer::Yaml(config_path.clone())]) {
        Ok(value) => {
            config = value;
        }
        Err(e) => {
            error!("Error loading config {:?}, error: {:?}", config_path, e);
            panic!("Failed to load config file with name {:?}!", config_path)
        }
    }

    for index in config.get_indices() {
        let index_name = index.get_name();

        // Initialize SOURCE client
        let mut source_es_client = utils::create_es_client(config.get_endpoint())
            .await
            .expect("Create source elastic client failed!");
        source_es_client.print_server_info();

        // if index.is_copy_mapping() {
        //     info!(
        //         "Copying mapping for {} (from: {}, to: {})",
        //         index_name, from, to
        //     );
        //     source_es_client
        //         .copy_mappings_to(&mut destination_es_client, index)
        //         .await;
        // }

        memory_stats!();

        info!("Check index {} done!", index_name);
    }

    info!("Application completed!");

    // Copy indices
}
