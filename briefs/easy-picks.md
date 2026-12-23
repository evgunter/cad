# ux/easy-picks: what is lit, and what can be picked again

Read `briefs/lane-common.md` first. Branch: `ux/easy-picks`, from up-to-date main. Six rows under `work/ux/`, one PR. Read each row whole: it holds the finding, where it is, and mostly the fix. Each was true when it was filed, so reproduce it on main first, and close out as moot (say so in the report) what is no longer so.

| row | what I want |
|---|---|
| `a-pattern-members-edges-cannot-be-re-picked-since-the-old-index-is-left-unread` (P2) | the re-pick lands. It is the most important here: a person can choose the edges of such a fillet only once. Find every write that can leave an unnamed variable unread, and not this one alone, and put the rule in one place |
| `a-sweeps-path-cannot-be-re-picked` | another path is read, and the exemption for a path in `re_pick_holds_its_read.rs` goes |
| `an-edge-a-blend-tool-lets-go-of-stays-lit-as-the-selection` | what a second click lets go of is not lit once the pointer leaves it, in all four tools that the row names |
| `a-hovered-datum-is-not-lit` | lit on hover as a profile's outline is, sized as the selected mark sizes it |
| `a-profiles-outline-covers-the-held-edges-it-lies-on` | a held edge looks held, whatever else lies on it. The same for a selected and a hovered one, unless you find a reason |
| `a-landed-datums-editor-has-no-door` (P2) | a datum's Properties opens its editor. Words: "Edit placement…" copies nothing here, so say what the editor does for a datum in the words that its title already has; tell me what you chose |

## Beware of

- `ux/frame-cost` is close to landing, and after it the nodes, variables and names of a `Doc` are written only through `nodes_mut`, `vars_mut` and `var_names_mut` (`crates/editor-core/src/kept.rs` on that branch). `ux/deleted-body` changes `insert_into` in `edit.rs`. Keep what you write in `edit.rs` small.
- What is drawn over what is one order, in one place. Do not add a second.
- Look at each of the three marks in a picture, at 1280×800 with `deviceScaleFactor` 2.
