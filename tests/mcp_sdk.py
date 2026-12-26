"""Integration smoke test with the separately installed official MCP Python v1 SDK."""
import asyncio
import json
import os
import sys
import tempfile
from pathlib import Path
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

async def check(binary, path, read_only):
    args = ["--db", str(path), "--scope", "sdk-test", "mcp"]
    if read_only:
        args.append("--read-only")
    async with stdio_client(StdioServerParameters(command=str(binary), args=args)) as (r, w):
        async with ClientSession(r, w) as session:
            await session.initialize()
            tools = {t.name for t in (await session.list_tools()).tools}
            assert {"memory_recall", "memory_get", "memory_context"} <= tools
            assert ("memory_remember" in tools) != read_only
            if not read_only:
                result = await session.call_tool("memory_remember", arguments={"kind": "semantic", "content": "sdk fixture pineapple", "source": "test"})
                assert not result.isError
            result = await session.call_tool("memory_recall", arguments={"query": "pineapple"})
            assert not result.isError
            records = json.loads(result.content[0].text)
            assert records[0]["memory"]["content"] == "sdk fixture pineapple"

async def main():
    binary = Path(sys.argv[1]).resolve()
    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / "memory.db"
        await check(binary, path, False)
        await check(binary, path, True)

if __name__ == "__main__":
    asyncio.run(main())
