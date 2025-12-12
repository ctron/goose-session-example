use goose::prelude::*;
use std::time::Duration;
use uuid::Uuid;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    GooseAttack::initialize()?
        .set_scheduler(GooseScheduler::Serial)
        .register_scenario(
            scenario!("A")
                .set_wait_time(Duration::from_secs(5), Duration::from_secs(15))?
                .register_transaction(transaction!(init).set_on_start())
                .register_transaction(transaction!(create))
                .register_transaction(transaction!(process))
                .register_transaction(transaction!(drop)),
        )
        .execute()
        .await?;

    Ok(())
}

#[derive(Debug)]
struct MyUserData {
    pub created: Option<Uuid>,
    pub processed: Option<Uuid>,
}

impl Drop for MyUserData {
    fn drop(&mut self) {
        log::warn!("Dropping MyUserData");
    }
}

async fn init(user: &mut GooseUser) -> TransactionResult {
    let old = user.get_session_data::<MyUserData>();

    log::info!("Initialized, (was: {old:?})");

    user.set_session_data(MyUserData {
        created: None,
        processed: None,
    });

    Ok(())
}

async fn create(user: &mut GooseUser) -> TransactionResult {
    let data = user
        .get_session_data_mut::<MyUserData>()
        .expect("must be initialized");

    if data.created.is_some() {
        log::warn!("create: Has created data");
    }
    if data.processed.is_some() {
        log::warn!("create: Has processed data");
    }

    let id = Uuid::new_v4();
    data.created = Some(id);
    // log::info!("created: {id}");

    Ok(())
}

async fn process(user: &mut GooseUser) -> TransactionResult {
    let data = user
        .get_session_data_mut::<MyUserData>()
        .expect("must be initialized");

    if data.created.is_none() {
        log::warn!("process: Missing data");
    }
    if data.processed.is_some() {
        log::warn!("process: Already has data");
    }

    data.processed = data.created.take();
    // log::info!("processed: {:?}", data.processed);

    Ok(())
}

async fn drop(user: &mut GooseUser) -> TransactionResult {
    let data = user
        .get_session_data_mut::<MyUserData>()
        .expect("must be initialized");

    if data.created.is_some() {
        log::warn!("drop: Has created data");
    }
    if data.processed.is_none() {
        log::warn!("drop: Missing processed data");
    }

    // log::info!("dropped: {:?}", data.processed);
    data.processed = None;

    Ok(())
}
