use soroban_sdk::{Address, Env, String, Symbol};

/// Emits an event when the factory deploys a new fleet instance.
#[allow(deprecated)]
pub fn emit_demo_deployed(env: &Env, tag: &String, instance: &Address) {
    env.events().publish(
        (Symbol::new(env, "demo_deploy"), tag.clone()),
        instance.clone(),
    );
}
