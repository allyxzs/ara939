//! ARA 939 · Auditoria de Agentes — decisões de agentes revisadas e
//! explicadas, 100% local em português.
//!
//! Trilha de decisões (fictícia na demo), replay passo a passo,
//! explicação de cada decisão (entradas, regra aplicada, alternativa
//! descartada) e achados de auditoria por regras determinísticas.
//! Só stdlib: nenhuma crate externa, nenhuma rede além de 127.0.0.1.

pub mod auditoria;
pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod web;
