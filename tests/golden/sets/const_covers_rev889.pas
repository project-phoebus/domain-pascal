{ Rev 8.89: a constant set of more than a longword that, rounded up to words,
  reaches the last value of the element's type is tested with no range check,
  its `lea' before the subtraction (codegen-patterns 5.1, "`in` on a constant
  set"): DOMAIN C 6.9 `move.w #239,D0; move.w (2,A0),D1; lea set(PC),A1;
  sub.w D1,D0; lsr.w #3,D0; btst D1,(0,A1,D0.w)' (reported by domain-c; bead
  domain-pascal-jrmql).  A shorter constant keeps the check. }
module const_covers_rev889;

type
  kind_t = (
    k0, k1, k2, k3, k4, k5, k6, k7, k8, k9,
    k10, k11, k12, k13, k14, k15, k16, k17, k18, k19,
    k20, k21, k22, k23, k24, k25, k26, k27, k28, k29,
    k30, k31, k32, k33, k34, k35, k36, k37, k38, k39,
    k40, k41, k42, k43, k44, k45, k46, k47, k48, k49,
    k50, k51, k52, k53, k54, k55, k56, k57, k58, k59,
    k60, k61, k62, k63, k64, k65, k66, k67, k68, k69,
    k70, k71, k72, k73, k74, k75, k76, k77, k78, k79,
    k80, k81, k82, k83, k84, k85, k86, k87, k88, k89);

procedure ccr_$covers(k: kind_t; var n: integer);
  options(val_param);
begin
  if k in [k3, k40, k60, k70, k81] then
    n := n + 1;
end;

procedure ccr_$shorter(k: kind_t; var n: integer);
  options(val_param);
begin
  if k in [k3, k40, k60, k70, k79] then
    n := n + 1;
end;
