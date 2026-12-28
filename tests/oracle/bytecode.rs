//! Compile the checked-in translation while preserving addresses at game and MOS boundaries.
use proc_macro::TokenStream;

/// Append a little-endian operand in interpreter read order.
fn word(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend(value.to_le_bytes());
}

/// Extract operands so statements with identical flag and timing logic share one opcode.
fn encode(line: &str, bytes: &mut Vec<u8>) -> String {
    let mut op = line.to_owned();
    if let Some((_, rest)) = line.split_once("g.call(") {
        let address = rest.split_once(')').unwrap().0;
        word(bytes, address.parse().unwrap());
        op = op.replace(&format!("g.call({address})"), "g.call(read_word(&mut pc))");
    }
    if let Some((_, rest)) = line.split_once("return 0x") {
        let address = rest.split_once(';').unwrap().0;
        word(bytes, u16::from_str_radix(address, 16).unwrap());
        // Consume conditional branch operands even when the branch is not taken.
        if line.contains("g.call(") {
            return op.replace(&format!("return 0x{address}"), "return read_word(&mut pc)");
        }
        let branch = op.replace(&format!("return 0x{address}"), "return target");
        return format!("let target=read_word(&mut pc);{branch}");
    }
    let (_, body) = line.split_once(';').expect("instruction cycle count");
    if let Some((_, address)) = body.split_once("g.state[") {
        let (prefix, address) = if let Some(s) = address.strip_prefix("g.ptr(") {
            ("g.ptr(", s)
        } else if let Some(s) = address.strip_prefix('(') {
            ("g.state[(", s)
        } else {
            ("g.state[", address)
        };
        let end = address.find(|c: char| !c.is_ascii_digit()).unwrap();
        let literal = &address[..end];
        let value = literal.parse::<u16>().expect("memory address");
        let indexed = address[end..].starts_with("u8.");
        let read = if indexed {
            bytes.push(u8::try_from(value).unwrap());
            "read_byte(&mut pc)"
        } else if let Ok(v) = u8::try_from(value) {
            bytes.push(v);
            "usize::from(read_byte(&mut pc))"
        } else {
            word(bytes, value);
            "usize::from(read_word(&mut pc))"
        };
        let suffix = if indexed { "u8" } else { "" };
        op = op.replace(
            &format!("{prefix}{literal}{suffix}"),
            &format!("{prefix}addr"),
        );
        op = op.replace(&format!("({literal}&255)"), "(addr&255)");
        return format!("let addr={read};{op}");
    }
    if (body.starts_with("g.add(")
        || body.starts_with("g.compare(")
        || (body.contains("=g.nz(") && !body.contains("wrapping_")))
        && let Some(i) = body.find(|c: char| c.is_ascii_digit())
    {
        let number = body[i..].split_once(')').unwrap().0;
        bytes.push(number.parse().expect("immediate operand"));
        let start = line.len() - body.len() + i;
        op.replace_range(start..start + number.len(), "read_byte(&mut pc)");
    }
    op
}

/// Emit the block map, bytecode and dispatch loop from the exact translator syntax.
#[proc_macro]
pub fn interpreter(_: TokenStream) -> TokenStream {
    let source = include_str!("logic.rs");
    let mut blocks = Vec::new();
    let mut code = Vec::new();
    let mut ops = Vec::new();
    let mut sprites = String::new();
    let mut sprite_block = false;
    for line in source.lines().skip(2) {
        if let Some(label) = line.strip_suffix("=>{") {
            let pc = u16::from_str_radix(label.strip_prefix("0x").unwrap(), 16).unwrap();
            sprite_block = matches!(pc, 0x192b | 0x1935 | 0x193f | 0x194b);
            blocks.push((pc, u16::try_from(code.len()).unwrap()));
            if !sprite_block {
                continue;
            }
        }
        if sprite_block {
            sprites.push_str(line);
            sprites.push('\n');
            continue;
        }
        if line == "}," || line.starts_with("_=>panic!") {
            continue;
        }
        let offset = code.len();
        code.push(0);
        let op = if let Some(next) = line.strip_suffix("},") {
            word(
                &mut code,
                u16::from_str_radix(next.strip_prefix("0x").unwrap(), 16).unwrap(),
            );
            "return read_word(&mut pc);".to_string()
        } else {
            assert!(
                line.starts_with("g.cycles+="),
                "unexpected instruction {line}"
            );
            encode(line, &mut code)
        };
        let id = ops.iter().position(|s| s == &op).unwrap_or_else(|| {
            ops.push(op);
            ops.len() - 1
        });
        code[offset] = u8::try_from(id).unwrap();
    }
    assert!(blocks.windows(2).all(|w| w[0].0 < w[1].0));

    // Address increments and instruction lengths fit in a byte. A zero
    // length skips a gap or a directly compiled block without mapping it.
    let mut spans = Vec::new();
    let mut previous = 0;
    for (i, &(address, start)) in blocks.iter().enumerate() {
        let end = blocks.get(i + 1).map_or(code.len(), |b| usize::from(b.1));
        let length = u8::try_from(end - usize::from(start)).unwrap();
        let mut gap = address - previous;
        while gap > 255 {
            spans.push((255, 0));
            gap -= 255;
        }
        spans.push((gap as u8, length));
        previous = address;
    }
    let mut dispatch = format!(
        "#[cfg(test)] static BLOCKS:&[(u16,u16)]=&{blocks:?};\n\
         const LAST_BLOCK:usize={previous};\n\
         static SPANS:&[(u8,u8)]=&{spans:?};\n"
    );
    // The inner sprite loop accounts for most calls on the gameplay replay.
    // Compile those arms verbatim, preserving the cycle checks between them.
    dispatch.push_str("#[inline]\n#[allow(unused_parens,clippy::all)]\n");
    dispatch.push_str("fn advance(g:&mut Game,block:u16)->u16 {match block {\n");
    dispatch.push_str(&sprites);
    dispatch.push_str("_=>interpret(g,block)}}\n");
    dispatch.push_str(
        r#"
#[allow(unused_parens,clippy::all)]
fn interpret(g:&mut Game,block:u16)->u16 {
    let mut pc=program_offset(block);
    let code=PROGRAM;
    let read_byte=|pc:&mut usize|{let b=code[*pc];*pc+=1;b};
    let read_word=|pc:&mut usize|u16::from_le_bytes([read_byte(pc),read_byte(pc)]);
    loop {match read_byte(&mut pc) {
"#,
    );
    for (i, op) in ops.iter().enumerate() {
        dispatch.push_str(&format!("{i}=>{{{op}}},\n"));
    }
    dispatch.push_str("_=>unreachable!(),}}}");
    dispatch.push_str(&format!("static PROGRAM:&[u8]=&{code:?};"));
    dispatch.parse().unwrap()
}
