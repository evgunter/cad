fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for (name, row) in topo::probe_rows::ROWS {
        let ok = std::panic::catch_unwind(row);
        let why = ok.as_ref().err().map(|e| e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default());
        println!("{} {name} {:.160}", if ok.is_ok() { "pass" } else { "RED " }, why.unwrap_or_default().replace('\n', " "));
    }
}
