use std::{env, error::Error};

use tabled::{Table, Tabled, settings::Style};
use zbus_systemd::zbus::{self};

use futures::future;

#[derive(Tabled)]
struct ServiceState {
    #[tabled(rename = "Name")]
    name: String,
    #[tabled(rename = "Enabled")]
    enabled: bool,
    state: String,
}

struct ServiceError {
    name: String,
    msg: String,
}

enum SR {
    Found(ServiceState),
    NotFound(ServiceError),
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let services: Vec<String> = env::args().skip(1).collect();

    if let Err(e) = run(services).await {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

async fn run(services: Vec<String>) -> Result<(), Box<(dyn Error + 'static)>> {
    let conn = zbus::Connection::session().await?;
    let manager = zbus_systemd::systemd1::ManagerProxy::new(&conn).await?;
    let state: Vec<SR> = future::join_all(services.into_iter().map(|s| async {
        let unit = manager.get_unit(s.clone()).await;
        if let Result::Ok(obj) = unit {
            let sconn = zbus_systemd::systemd1::UnitProxy::new(&conn, obj)
                .await
                .unwrap();
            SR::Found(ServiceState {
                name: s,
                enabled: sconn.load_state().await.unwrap() == "loaded",
                state: sconn.sub_state().await.unwrap(),
            })
        } else {
            SR::NotFound(ServiceError {
                name: s,
                msg: "Service not found!".to_owned(),
            })
        }
    }))
    .await;
    let mut states = Vec::new();
    let mut errs = Vec::new();

    for item in state {
        match item {
            SR::Found(state) => states.push(state),
            SR::NotFound(error) => errs.push(error),
        }
    }

    if errs.len() != 0 {
        errs.into_iter()
            .for_each(|msg| println!("Error: Cannot find service {}: {}", msg.name, msg.msg));
    }
    if states.len() != 0 {
        let mut table = Table::new(states);
        println!("{}", table.with(Style::markdown()));
    }

    Ok(())
}
