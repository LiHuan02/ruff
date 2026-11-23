pub(crate) mod shebang;

use ruff_python_ast::script::ScriptTag;
use ruff_python_ast::token::Tokens;
use ruff_source_file::LineRanges;
use ruff_text_size::{Ranged, TextRange, TextSize};

/// Return a leading shebang and any immediately following script metadata block.
pub(crate) fn leading_header_range(source: &str, tokens: &Tokens) -> Option<TextRange> {
    let shebang = shebang::leading_shebang_range(source, tokens);
    let start = shebang.map_or(TextSize::ZERO, |range| range.end());
    if let Ok(script) = ScriptTag::parse_at(source, usize::from(start)) {
        Some(TextRange::new(
            shebang.map_or(start, |range| range.start()),
            source.full_line_end(script.end()),
        ))
    } else {
        shebang
    }
}
