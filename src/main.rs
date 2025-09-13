use zbus_systemd::zbus;

type ExResult<T> = Result<T, Box<dyn std::error::Error + 'static>>;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

async fn run() -> ExResult<()> {
    let conn = zbus::Connection::system().await?;
    let manager = zbus_systemd::systemd1::ManagerProxy::new(&conn).await?;
    let target = manager.get_default_target().await?;
    println!("Default target: '{}'", target);
    Ok(())
}
