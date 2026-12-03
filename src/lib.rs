//! # linkxtr-qrcode
//!
//! A clean, modern, pure-Rust QR code generator with full feature parity to
//! `linkxtr/laravel-qrcode` and first-class integration with **Laravel for Rust**.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod cache;
pub mod colors;
pub mod config;
pub mod data_types;
pub mod enums;
pub mod error;
pub mod generator;
#[cfg(feature = "laravel")]
pub mod laravel;
pub mod macros;
pub mod prelude;
pub mod renderers;
pub mod result;
