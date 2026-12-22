{ Execution test (bead domain-pascal-jpbco): a field of an `in' parameter
  that is `univ' assigned, in the caller's object, and read back
  (/lib/ftnlib inq_error 0x9066 `bclr #7,(A2); movea.l (100,A3),A1; move.l
  (A2),(A1)').
  call: IUF_$TRY l:41
  call: IUF_$TRY l:-7
  expect:
    42
    42
    0
    -6
    -6
    0
}
module iuf;
%include 'exec.ins.pas';

type
  st_t = record
    code: integer32;
    fail: boolean;
  end;
  long_ptr_t = ^integer32;

procedure iuf_$clear(in st: univ st_t; p: long_ptr_t);
begin
  if p <> nil then begin
    st.fail := false;
    st.code := st.code + 1;
    if st.fail then p^ := -1 else p^ := st.code;
  end;
end;

procedure iuf_$try(l: integer32); options(val_param);
var
  st: st_t;
  k: integer32;
begin
  st.code := l;
  st.fail := true;
  k := 0;
  iuf_$clear(st, addr(k));
  exec_$logv_l(k);
  exec_$logv_l(st.code);
  if st.fail then exec_$logv_l(1) else exec_$logv_l(0);
end;
