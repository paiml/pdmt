//! Quality enforcement module for PDMT with PAIML integration
//!
//! This module provides comprehensive quality enforcement capabilities
//! including PMAT quality mode proxy integration, coverage enforcement,
//! doctest validation, property test requirements, and SATD detection.

#[cfg(feature = "quality-proxy")]
pub mod proxy;

#[cfg(feature = "quality-proxy")]
pub mod enforcement;

#[cfg(feature = "quality-proxy")]
pub mod gates;

#[cfg(feature = "quality-proxy")]
pub use proxy::{ProxyConfig, ProxyMode, ProxyRequest, ProxyResponse, QualityProxy};

#[cfg(feature = "quality-proxy")]
pub use enforcement::{EnforcementConfig, EnforcementResult, QualityEnforcer};

#[cfg(feature = "quality-proxy")]
pub use gates::{GateResult, QualityGate, QualityGatePipeline};
