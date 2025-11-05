# Experimenting with MQTT in Rust

I curiously exploring queue in Rust, found MQTT may a good candidate. So
I tried a simple setup by running Rust in host-machine, and connect to MQTT deployed
using a simple docker-compose setup.

What i learned from this experiment:

1. i was distracted by the dashboard and wonder if redis has similar dashboard, i found Redis Insight! and i may try it in the future!
2. tried the concept, but rust support is lacking, i found zeroMq, maybe i should try it, this rabbitMq only support Stream feature, but i need a queue worker.

How to setup if you want to try to:

1. Just run `docker compose up -d` (of course you need to install docker first)
2. Run `cargo run --bin receive` and `cargo run --bin send`

The `send.rs` will stop immediately after sending a message, the `receive.rs` will print the message on screen.