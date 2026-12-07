# top=add
# Toolchain smoke test only. Not part of the project.

import cocotb
from cocotb.triggers import Timer
from spade import SpadeExt


@cocotb.test()
async def adds(dut):
    s = SpadeExt(dut)
    s.i.a = "3"
    s.i.b = "4"
    await Timer(1, unit="ns")
    s.o.assert_eq("7")
