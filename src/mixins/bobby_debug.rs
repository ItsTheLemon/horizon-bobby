// ClientChunkCacheMixin.bobbyDebugString: Bobby's counts end the client's chunk source line.
// The line is private to the F3 display once added, so the method is written out with them.
fn bobby_debug(game: &Game<'_>, d: &mut Displayer, server: Option<&ServerDebug>) -> ::core::ops::ControlFlow<()> {
    let Some(counts) = mod_bobby::debug_string() else {
        return ::core::ops::ControlFlow::Continue(());
    };
    if game.player.is_none() {
        return ::core::ops::ControlFlow::Continue(());
    }
    let range = game.remote.as_ref().map_or(game.settings.render_distance, |r| r.view_distance);
    let side = (2 * (range.max(2) + 3) + 1) as usize;
    let loaded = game.world.chunks.len();
    d.line(format!(
        "Chunks[C] W: {}, {loaded} E: {},{},{loaded} {counts}",
        side * side,
        game.debug_entity_count(),
        game.debug_entity_sections()
    ));
    if let Some(line) = server.and_then(|s| s.chunks.clone()) {
        d.line(line);
    }
    ::core::ops::ControlFlow::Break(())
}
