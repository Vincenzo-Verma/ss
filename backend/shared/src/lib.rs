//! Shared library for ERP microservices
//! 
//! This crate provides common functionality used across all services:
//! - Database connection pools (ATP Primary/Replica)
//! - Redis cache client
//! - JWT authentication utilities
//! - Error handling
//! - Common models and types

pub mod auth;
#[cfg(feature = "backend")]
pub mod cache;
#[cfg(feature = "backend")]
pub mod config;
#[cfg(feature = "backend")]
pub mod db;
pub mod error;
pub mod models;
#[cfg(feature = "backend")]
pub mod middleware;
