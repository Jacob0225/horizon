//! Visual positions for the slots of the stock crafting table.
pub trait Hooks {
    /// Edit the crafting table's nine input positions followed by its result.
    /// Each pair is the item box's top-left in GUI pixels relative to the
    /// table panel. Only a server-opened vanilla crafting table asks this
    /// question. Personal inventory and mod menus keep their own layouts.
    ///
    /// The table reserves the area x=26..158, y=16..54 for these positions.
    /// The whole edit is rejected if any position is outside those ranges,
    /// is non-finite, or would overlap another slot's 18-pixel hover box.
    /// The same positions drive rendering, mouse and controller navigation.
    /// Keep the query pure. Its result is held for the current frame.
    /// Slot identities, item transactions, and server validation are unchanged.
    #[hook(
        side = "client",
        contract = "collect",
        out = "positions",
        neoforge = "none",
        cancellable = false
    )]
    fn crafting_table_slots();
}
