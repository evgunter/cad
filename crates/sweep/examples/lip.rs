//! REVIEW probe: the thin lip of verbs_shell.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs, unused_imports, dead_code)]

#[path = "../tests/common/cavity.rs"] mod cavity;
#[path = "../tests/common/shell_operands.rs"] mod shell_operands; use shell_operands::lipped_block; use geom_core::Tol; use sweep::test_support::finished;
fn main(){ let tol=Tol::witness(); for _ in 0..3 { let b=finished("lip", lipped_block(0.1,0.3,0.2), tol); let e=topo::shell(&b,0.1,tol,geom_core::WorkAllowance::ONE).err(); println!("{}", format!("{e:?}").chars().take(420).collect::<String>()); } }
