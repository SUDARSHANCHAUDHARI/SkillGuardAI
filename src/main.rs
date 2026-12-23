mod baseline;
mod cli;
mod engine;
mod findings;
mod mcp;
mod report;
mod rules;
mod sarif;
mod score;
mod skill;
mod taint;
mod walker;

fn main() {
    std::process::exit(cli::run());
}
