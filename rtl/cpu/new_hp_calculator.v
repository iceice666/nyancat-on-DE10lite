module new_hp_calculator (
    input  wire [1:0]  alloc_size_select,
    input  wire [31:0] hp,
    input  wire [31:0] tos,
    input  wire [7:0]  byte2,
    input  wire [15:0] imm16,

    output wire [31:0] new_hp
);

    reg [15:0] n ;

    always @(*) begin
        case(alloc_size_select)
            0: n = 1;
            1: n = imm16;
            2: n = byte2;
            3: n = tos >> 3;
            default: ;
        endcase
    end
    assign new_hp =  hp + ((4 * (1 + n) + 7) & ~3'b111);
endmodule
