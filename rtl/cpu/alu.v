`define NIL 32'h6
`define T 32'hE


module alu(
    input  wire [7:0] opcode,
    input  wire [31:0] in1,
    input  wire [31:0] in2,

    output reg [31:0] out,
    output reg trap,
    output reg [7:0] cause
    
);

    wire [2:0] kind = opcode[7:5];
    wire [4:0] code = opcode[4:0];
    wire [31:0] signed a = kind == 3'b101 ? $signed(in1) : in1;
    wire [31:0] signed b = code == 5'b00110 || code == 5'b00111 || code == 5'b01000  ? 
                     kind == 3'b101 ? 3 :{27'b0, in2[4:0]}
                     : in2;


    // TOOD; handle overflow
    always @(*) begin
        trap = 0;
        cause = 0;
        out = 114514;

        case(code)
            5'b00000: out = a + b;
            5'b00001: out = a - b;
            5'b00010: out = a & b;
            5'b00011: out = a | b;
            5'b00100: out = a ^ b;
            5'b00101: out = ~a;
            5'b00110: out = a << b;
            5'b00111: out = a >> b;
            5'b01000: out = $signed(a) >>> $signed(b);
            5'b01001: out = a == b ? `T : `NIL;
            5'b01010: out = a < b ? `T : `NIL;
            5'b01011: out = $signed(a) < $signed(b) ? `T : `NIL;
            5'b01100: begin trap = 1; cause = 9; end 
            5'b01101: begin trap = 1; cause = 9; end 
            5'b01110: begin trap = 1; cause = 9; end 
            5'b01111: out = ~a + 1;
            5'b10000: out = a <= b ? `T : `NIL;
            5'b10001: out = a > b ? `T : `NIL;
            5'b10010: out = a >= b ? `T : `NIL;
            5'b10011: out = a[2:0] << 3;
            5'b10100: out = a & 32'hFFFFFFF8;
            5'b10101: out = (a & 32'hFFFFFFF8) | b[2:0];
            5'b10110: out =  (a[2:0] == b[2:0]) ? `T : `NIL;
        endcase

    end


endmodule
