//! A reader in the interpreter.

use std::sync::OnceLock;

use wasmi::{
    CompilationMode, Config, Engine, Error, Linker, Module, Store, StoreLimits, StoreLimitsBuilder,
    TrapCode,
};

use crate::{Cap, Line, Refusal, answer};

/// What a reader may use for one string.
#[derive(Clone, Copy)]
pub(crate) struct Caps {
    /// In the interpreter's own count, which another version of it may take
    /// differently.
    pub(crate) steps: u64,
    /// In bytes.
    pub(crate) memory: usize,
}

/// Over 417 fonts the most steps were 331 million (a line of Urdu in Noto
/// Nastaliq) and the most memory 23 MB (a font of 11 MB).
pub(crate) const CAPS: Caps = Caps {
    steps: 10_000_000_000,
    memory: 512 << 20,
};
/// Calls within calls, and the bytes that they may hold between them. None of
/// those fonts reached 40 and 16 KiB.
const DEPTH: usize = 1_000;
const DEPTH_BYTES: usize = 1 << 20;

/// The request's tags, and the version of the call: `font-readers/CALL.md`.
const FONT: u32 = 1;
const TEXT: u32 = 2;
const CALL: &str = "outlines_1";

fn engine() -> &'static Engine {
    static ENGINE: OnceLock<Engine> = OnceLock::new();
    ENGINE.get_or_init(|| {
        let mut config = Config::default();
        config
            .consume_fuel(true)
            // Translating as functions are first called would count steps
            // against whichever string came first.
            .compilation_mode(CompilationMode::Eager)
            .set_max_recursion_depth(DEPTH)
            .set_max_stack_height(DEPTH_BYTES)
            .allow_start_fn(false)
            .wasm_multi_memory(false)
            .wasm_tail_call(false)
            .wasm_extended_const(false);
        Engine::new(&config)
    })
}

/// A reader's file made ready to run.
pub(crate) fn translate(file: &[u8]) -> Result<Module, Refusal> {
    Module::new(engine(), file).map_err(|_| broken("its file is not one that can be run"))
}

pub(crate) fn run(module: &Module, caps: Caps, font: &[u8], text: &str) -> Result<Line, Refusal> {
    let answer = answer_to(module, caps, &request(font, text))?;
    answer::read(&answer, text)
}

pub(crate) fn request(font: &[u8], text: &str) -> Vec<u8> {
    let mut record = Vec::with_capacity(font.len() + text.len() + 16);
    for (tag, field) in [(FONT, font), (TEXT, text.as_bytes())] {
        record.extend(tag.to_le_bytes());
        // Past `u32` the whole request is past the cap on memory, which
        // `answer_to` checks before it reads any of this.
        record.extend((field.len() as u32).to_le_bytes());
        record.extend(field);
    }
    record
}

/// The answer to one request, from a fresh instance.
pub(crate) fn answer_to(module: &Module, caps: Caps, request: &[u8]) -> Result<Vec<u8>, Refusal> {
    let len = u32::try_from(request.len())
        .ok()
        .filter(|_| request.len() < caps.memory)
        .ok_or(Refusal::Capped(Cap::Memory))?;
    let limits = StoreLimitsBuilder::new()
        .memory_size(caps.memory)
        .trap_on_grow_failure(true)
        .build();
    let mut store: Store<StoreLimits> = Store::new(module.engine(), limits);
    store.limiter(|limits| limits);
    store.set_fuel(caps.steps).map_err(stopped)?;
    // A linker that holds nothing: a file that imports anything fails here.
    let instance = Linker::new(module.engine())
        .instantiate_and_start(&mut store, module)
        .map_err(|_| broken("its file asks for more than a reader is given"))?;
    let lacks = |_| broken("it does not have the call's exports");
    let space = instance.get_typed_func::<u32, u32>(&store, "space");
    let space = space.map_err(lacks)?;
    let outlines = instance.get_typed_func::<(u32, u32), u64>(&store, CALL);
    let outlines = outlines.map_err(lacks)?;
    let memory = instance
        .get_memory(&store, "memory")
        .ok_or_else(|| broken("it does not have the call's exports"))?;

    let at = space.call(&mut store, len).map_err(stopped)?;
    memory
        .write(&mut store, at as usize, request)
        .map_err(|_| broken("it gave space that it does not have"))?;
    let answer = outlines.call(&mut store, (at, len)).map_err(stopped)?;
    let (at, len) = ((answer >> 32) as usize, answer as u32 as usize);
    let answer = memory.data(&store).get(at..at.saturating_add(len));
    answer
        .map(<[u8]>::to_vec)
        .ok_or_else(|| broken("its answer is outside its memory"))
}

fn stopped(error: Error) -> Refusal {
    match error.as_trap_code() {
        Some(TrapCode::OutOfFuel) => Refusal::Capped(Cap::Steps),
        Some(TrapCode::GrowthOperationLimited) => Refusal::Capped(Cap::Memory),
        Some(TrapCode::StackOverflow) => Refusal::Capped(Cap::Depth),
        _ => Refusal::Trapped {
            what: error.to_string(),
        },
    }
}

fn broken(what: &'static str) -> Refusal {
    Refusal::Broken { what }
}
