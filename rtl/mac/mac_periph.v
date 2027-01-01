module mac_periph(
  input wire clk,
  input wire reset,
  input wire io_we,
  input wire io_re,
  input wire [31:0] address,
  input wire [31:0] write_data,

  output reg result_select,
  output wire signed [31:0] result
);
  wire [3:0] index;
  wire x_we;
  wire w_we;
  wire clear;
  wire result_re;

  mac_decoder u_mac_decoder(
    .io_we(io_we) , .io_re(io_re), .address(address),
    .x_we(x_we), .w_we(w_we), .clear(clear), .index(index), .result_re(result_re)
  );

  mac u_mac(
    .clk(clk), .reset(reset),
    .write_data(write_data), .x_we(x_we), .w_we(w_we), .clear(clear), .index(index), 
    .result(result)
  );

  always @(posedge clk) begin 
    if (reset) result_select <= 0;
    else result_select <= result_re;
  end


endmodule
