//! The left-side counterpart of the container room query.
pub trait Hooks {
    /// Room left of a container in GUI pixels, including the gap to the window.
    /// Raise `left` to the largest requested width. The existing `screen_room`
    /// hook reserves the right side. If both sides fit, the window shifts to
    /// center their combined footprint. The recipe book owns the left side
    /// while open, so left requests are ignored then.
    ///
    /// This is a pure layout query. The screen rectangle is before reservation.
    /// Like `screen_room`, it is memoized per frame and screen, and invalid
    /// amounts count as zero. It does not change server menu slots.
    #[hook(
        side = "client",
        contract = "collect",
        out = "left",
        neoforge = "none",
        cancellable = false
    )]
    fn screen_room_left();
}
