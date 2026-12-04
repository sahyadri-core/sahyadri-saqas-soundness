use fri_soundness::{calculate, FriParams, Regime};

fn main() {
    let configs = [
        ("SAQAS 60q Johnson (simple)", FriParams::saqas_60(), Regime::Johnson),
        ("SAQAS 60q Johnson (conservative)", FriParams::saqas_60_conservative(), Regime::Johnson),
        ("SAQAS 72q Johnson (simple)", FriParams::saqas_72(), Regime::Johnson),
        ("SAQAS 72q Johnson (conservative)", FriParams::saqas_72_conservative(), Regime::Johnson),
        ("SAQAS 72q Capacity (simple)", FriParams::saqas_72(), Regime::Capacity),
    ];

    for (name, params, regime) in configs {
        let result = calculate(&params, regime);
        println!("=== {} ===", name);
        println!("{}", serde_json::to_string_pretty(&result).unwrap());
        println!();
    }
}
