{ Golden: codegen-patterns 5.5, a constant stored into a one-bit packed
  field that is not a boolean, in a program: `bset'/`bclr' of its bit,
  as a boolean's (Reported by ../source: SR10.2 /com/os's os_subs.pas,
  v2058, `attr.cc := stream_$f77_cc', `bset #1').  The kernel sets such
  a field with `ori.w' (PROC2_$DELIVER_PENDING_INTERNAL 0xE3ED80). }
program onebit_enum_field;
type cc_t = (cc_none, cc_f77);
     attr_t = packed record a: 0..63; cc: cc_t; b: boolean; end;
var attr: attr_t;
begin
  attr.cc := cc_f77;
  attr.cc := cc_none;
end.
