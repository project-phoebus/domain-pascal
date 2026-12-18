{ codegen-patterns 7.1 ("Two variables in memory"); bead
  domain-pascal-jqp0.  A pointer held in an address register against a
  variable: `cmpa.l M,An' (SAU9 PROC1_$SET_VT 0x3C416C7A `cmpa.l
  PROC1_$CURRENT_PCB,A2'; the instruction of SAU2's 20 `movea.l M1,An;
  cmpa.l M2,An' sites, 0xE01A7E).  The local here is assigned from a
  pointer function (section 3, "Pointer locals").
  Two pointers in memory, `movea.l M1,An; cmpa.l M2,An' (0xE01A7E;
  /lib/gprlib tri_decomp 0x7009C), and a pointer against a field's
  address, `lea (8,A2),A0; cmpa.l (16,A2),A0' (tri_decomp 0x705F6; gap 92,
  bead domain-pascal-bxzi). }
module ptr_compare;
type
  pcb_t = record vtimer: integer32; end;
  pcb_ptr_t = ^pcb_t;
var
  current_pcb: pcb_ptr_t;
function find_pcb(in n: integer): pcb_ptr_t; extern;
procedure stop_timer(in n: integer); extern;
procedure p_$set(in n: integer);
var
  pcb: pcb_ptr_t;
begin
  pcb := find_pcb(n);
  if pcb = current_pcb then
    stop_timer(n);
  pcb^.vtimer := 0;
end;

type
  node_ptr_t = ^node_t;
  node_t = record
    next: node_ptr_t;
    prev: node_ptr_t;
    first: record n, m: integer32; end;
    top: univ_ptr;
  end;

procedure p_$two(in a, b: node_t); options(val_param);
begin
  if a.next <> b.prev then
    stop_timer(1);
end;

procedure p_$field(in a: node_t); options(val_param);
begin
  if a.top <> addr(a.first) then
    stop_timer(1);
end;
