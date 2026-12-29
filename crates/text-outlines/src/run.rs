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
    /// More of them for each byte of the string.
    pub(crate) steps_for_a_byte: u64,
    /// In bytes.
    pub(crate) memory: usize,
    /// Entries, in all of its tables together. They are the host's memory and
    /// not the reader's.
    pub(crate) table: usize,
    /// In bytes. The host holds about four times as many while it reads them.
    pub(crate) answer: usize,
}

impl Caps {
    fn steps(&self, text: usize) -> u64 {
        let more = self.steps_for_a_byte.saturating_mul(text as u64);
        self.steps.saturating_add(more)
    }
}

/// A short string that reaches the cap on steps does so in seconds: 2 to 12,
/// by what it spends them on, on the machines that this was written on.
pub(crate) const CAPS: Caps = Caps {
    steps: 2_000_000_000,
    steps_for_a_byte: 4_000_000,
    memory: 512 << 20,
    table: 10_000,
    answer: 64 << 20,
};
/// Calls within calls, and the bytes that they may hold between them.
const DEPTH: usize = 1_000;
const DEPTH_BYTES: usize = 1 << 20;

/// The most that any of 434 fonts took, by the reader of harfrust 0.16.2 over
/// the texts of `font-readers/native-check`: steps for a short line (Urdu in
/// Noto Nastaliq), steps for each byte of a long one (the same), memory (a
/// font of 11 MB), and calls within calls.
const MOST: [u64; 4] = [322_163_891, 823_201, 22_872_064, 40];
/// Far enough above those for a font not tried, and near enough for a stop to
/// come in seconds.
const _: () = assert!(
    CAPS.steps > 5 * MOST[0]
        && CAPS.steps < 10 * MOST[0]
        && CAPS.steps_for_a_byte > 4 * MOST[1]
        && CAPS.steps_for_a_byte < 10 * MOST[1]
        && CAPS.memory as u64 > 20 * MOST[2]
        && DEPTH as u64 > 20 * MOST[3]
);

/// What a request says beside the font and the text: two tags, two lengths.
const HEADS: usize = 16;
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
            // Of what the interpreter can run, no more than the page allows.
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
    // Before either is copied.
    if font.len().saturating_add(text.len()) >= caps.memory - HEADS {
        return Err(Refusal::Capped(Cap::Memory));
    }
    let answer = answer_to(module, caps, &request(font, text), text.len())?;
    answer::read(&answer, text)
}

pub(crate) fn request(font: &[u8], text: &str) -> Vec<u8> {
    let mut record = Vec::with_capacity(font.len() + text.len() + HEADS);
    for (tag, field) in [(FONT, font), (TEXT, text.as_bytes())] {
        record.extend(tag.to_le_bytes());
        // `run` has checked that the whole is under the cap on memory.
        record.extend((field.len() as u32).to_le_bytes());
        record.extend(field);
    }
    record
}

/// The answer to one request, whose text is of `text` bytes, from a fresh
/// instance.
pub(crate) fn answer_to(
    module: &Module,
    caps: Caps,
    request: &[u8],
    text: usize,
) -> Result<Vec<u8>, Refusal> {
    let len = u32::try_from(request.len()).map_err(|_| Refusal::Capped(Cap::Memory))?;
    let limits = StoreLimitsBuilder::new()
        .memory_size(caps.memory)
        .tables(1)
        .table_elements(caps.table)
        .trap_on_grow_failure(true)
        .build();
    let mut store: Store<StoreLimits> = Store::new(module.engine(), limits);
    store.limiter(|limits| limits);
    store.set_fuel(caps.steps(text)).map_err(stopped)?;
    // A linker that holds nothing: a file that imports anything fails here.
    let instance = Linker::new(module.engine())
        .instantiate_and_start(&mut store, module)
        .map_err(|_| broken("its file asks for more than a reader is given"))?;
    let lacks = || broken("it does not have the call's exports");
    let space = instance.get_typed_func::<u32, u32>(&store, "space");
    let space = space.map_err(|_| lacks())?;
    let outlines = instance.get_typed_func::<(u32, u32), u64>(&store, CALL);
    let outlines = outlines.map_err(|_| lacks())?;
    let memory = instance.get_memory(&store, "memory").ok_or_else(lacks)?;

    let at = space.call(&mut store, len).map_err(stopped)?;
    memory
        .write(&mut store, at as usize, request)
        .map_err(|_| broken("it gave space that it does not have"))?;
    let answer = outlines.call(&mut store, (at, len)).map_err(stopped)?;
    let (at, len) = ((answer >> 32) as usize, answer as u32 as usize);
    if len > caps.answer {
        return Err(Refusal::Capped(Cap::Memory));
    }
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
        _ => Refusal::Trapped,
    }
}

fn broken(what: &'static str) -> Refusal {
    Refusal::Broken { what }
}
