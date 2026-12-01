FROM rust:1.100.1-bookworm

WORKDIR /workspace

# Installation des composants de développement Rust.
RUN rustup component add rustfmt clippy

# Commande exécutée par défaut.
CMD ["cargo", "run", "--release"]
