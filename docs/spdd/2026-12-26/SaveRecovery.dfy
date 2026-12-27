// Laws under the one-writer disk contract in SAVE-RECOVERY-MODEL.md
//
// L1  A cut preserves J, N, O and publication history and forgets the entire
//     operation. Only N can contain a prefix (including zero bytes). Even a
//     complete N has no authority before installation.
// L2  Only successful N -> J publishes. Replacement is atomic. Refusal keeps
//     both names unchanged. In the swap gap O holds the last publication,
//     and after installation J wins even before cleanup or confirmation.
// L3  Restart never changes the publication or N. Repair moves O only into
//     an absent J. A further cut on either side of repair is safe. Completed
//     recovery reads exactly the last published bytes, absent iff none.
// L4  From ready, any uninterrupted save (including a retry after recovery)
//     publishes its own complete bytes under either policy.
// L5  From empty or one complete J, after every finite history of operations,
//     retries and cuts, uninterrupted recovery satisfies L3. No bound on the
//     history and no progress assumption while power keeps failing.
