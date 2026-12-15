use clap::ValueEnum;

#[derive(Debug, Clone, ValueEnum)]
pub enum TypeOfProject {
    React,
    NestJs,
}
