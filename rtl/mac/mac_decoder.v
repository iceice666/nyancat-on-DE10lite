module mac_decoder (
  input wire io_we,
  input wire io_re,
  input wire [31:0] address,

  output wire [3:0] index,
  output wire x_we,
  output wire w_we,
  output wire clear,
  output wire result_re
);

  assign index = address[5:2];
  assign x_we = address[7] && address[6] == 0 && io_we;
  assign w_we = address[7] && address[6] == 1 && io_we;
  assign clear = address == 32'hFF78 && io_we;
  assign result_re = address == 32'hFF7C && io_re;
endmodule
