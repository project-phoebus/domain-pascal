//! `--size-class-layout`: the unit's large statics, addressed absolutely
//! (codegen-patterns 2, "Size-class layout"; Reported by ../source).
//!
//! The SR10.2 /com compiler places a unit's large statics after its size
//! classes (`dpc_sema`, `place_static_classes`) and reaches them through
//! their absolute addresses, never `(d,A5)`, even where they start below
//! A5+0x8000: /com/pst's proc_lists at +0x3618 (A5 0x104A0) is `movea.l
//! #0x13AB8,An` for an element and `clr.w 0x15AB8` for a field; /com/
//! ctnode's lists `pea 0x2F3D0` for an element; /com/fpat's patterns
//! `movea.l #0x110F0`; /com/lst's avg `#0x157B4`.
//!
//! This pass rewrites the function before selection: a large static is
//! reached as another unit's object would be, through the data block's
//! label ([`crate::emit::data_base_label`]) as an [`Addr::Symbol`].  A
//! scalar, a field or a constant element is `(label+offset).l`.  An
//! array's element is formed off `movea.l #label+bias,An`, the lower
//! bound and field offsets in the displacement as for another unit's
//! array (codegen-patterns 5.2), the bias the large statics' start plus
//! the multiple of 60000 nearest the array's offset from it
//! ([`super::Selector::symbol_bias`]): the region is reached as an
//! overlay section of its own.  Every base the images show is so: pst's
//! `#0x13AB8` (the region's start) for proc_lists and names (displacement
//! 0x3FC0), `#0x30F78` (+ 120000) for infos (-0x56B0), `#0x129FD8` (+
//! 1140000) for l1_infos (0x18F0); ctnode's `#0x21F50`, `#0x309B0`,
//! `#0x3F410` (+ 60000, 120000, 180000 from its region at +0x33D8) for its
//! three lists; fpat's and lst's the region's start.

use std::borrow::Cow;

use dpc_ir::{Addr, Function};

use super::addrs_mut;

/// `f` with its references to the unit's large statics
/// ([`Function::large_statics_from`]) made through the data block's
/// label, as the module doc says (`f` itself when it has none).
pub(super) fn absolute_large_statics(f: &Function) -> Cow<'_, Function> {
    let Some(from) = f.large_statics_from else {
        return Cow::Borrowed(f);
    };
    let label = crate::emit::data_base_label(&f.data_section);
    let mut g = f.clone();
    let mut changed = false;
    addrs_mut(&mut g.body, &mut |a| {
        if let Addr::Static(o) = a {
            if *o >= from {
                *a = Addr::Symbol {
                    name: label.clone(),
                    offset: *o,
                };
                changed = true;
            }
        }
    });
    if changed {
        Cow::Owned(g)
    } else {
        Cow::Borrowed(f)
    }
}
