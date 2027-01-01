// 由 tbgen.py 產生，請改 spec 而不是改這個檔案
// mode: seq_pre — 負緣套用輸入 → 等 settle → 檢查 (正緣之前的組合輸出)；下一個正緣才寫入
// CSV (sim/golden/mac_periph.csv) 欄位順序:
//   reset,io_we,io_re,address,write_data,e_result_select,e_result,name
`timescale 1ns/1ps

module tb_mac_periph;
  // DUT 輸入 (CSV 讀到 c_* 之後，在對的時間點才 apply)
  reg          reset, io_we, io_re;
  reg  [31:0]  address, write_data;
  reg          c_reset, c_io_we, c_io_re;
  reg  [31:0]  c_address, c_write_data;
  // DUT 輸出
  wire         result_select;
  wire [31:0]  result;
  // 期望值 (x = 不在乎)
  reg          e_result_select;
  reg  [31:0]  e_result;

  reg [8*64-1:0] name;
  reg [8*256-1:0] line;
  integer fd, n, lineno, errors, line_bad;

  reg clk = 0;
  always #5 clk = ~clk;

  mac_periph u_mac_periph (
    .clk(clk),
    .reset(reset),
    .io_we(io_we),
    .io_re(io_re),
    .address(address),
    .write_data(write_data),
    .result_select(result_select),
    .result(result)
  );

  // want 裡的 x/z bit 視為不在乎
  function match;
    input [31:0] got, want;
    begin
      match = ((got ^ want) === (want ^ want));
    end
  endfunction

  task check;
    input [8*13-1:0] sig;
    input [31:0] got, want;
    begin
      if (!match(got, want)) begin
        if (!line_bad)
          $display("FAIL line %0d (%0s)", lineno, name);
        line_bad = 1;
        $display("  %0s: got=%0h expected=%0h", sig, got, want);
      end
    end
  endtask

  task apply_inputs;
    begin
      reset = c_reset;
      io_we = c_io_we;
      io_re = c_io_re;
      address = c_address;
      write_data = c_write_data;
    end
  endtask

  task check_outputs;
    begin
      line_bad = 0;
      check("result_select", result_select, e_result_select);
      check("result", result, e_result);
      if (line_bad) begin
        errors = errors + 1;
        $display("  in  reset=%b io_we=%b io_re=%b address=%h write_data=%h", reset, io_we, io_re, address, write_data);
      end
    end
  endtask

  initial begin
    reset = 0;
    io_we = 0;
    io_re = 0;
    address = 0;
    write_data = 0;

    fd = $fopen("sim/golden/mac_periph.csv", "r");
    if (fd == 0) begin
      $fatal(1, "cannot open sim/golden/mac_periph.csv");
    end

    n = $fgets(line, fd);   // 跳過 header
    lineno = 1;
    errors = 0;

    while ($fgets(line, fd)) begin
      lineno = lineno + 1;
      n = $sscanf(line,
        "%h,%h,%h,%h,%h,%h,%h,%s",
        c_reset, c_io_we, c_io_re, c_address, c_write_data,
        e_result_select, e_result, name);

      if (n == 8) begin
        @(negedge clk);
        apply_inputs;
        #1;          // 組合輸出穩定，下一個正緣才寫入
        check_outputs;
      end else if (n > 0) begin
        $display("line %0d: parse error, got %0d of 8 fields", lineno, n);
        errors = errors + 1;
      end
    end

    @(posedge clk);   // 讓最後一列也寫進去
    #1;
    $fclose(fd);
    if (errors != 0)
      $fatal(1, "done, %0d errors", errors);
    $display("done, 0 errors");
    $finish;
  end
endmodule
