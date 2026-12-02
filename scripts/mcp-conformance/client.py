"""Official Python SDK adapter. JSON-lines IPC is only between test drivers."""
import asyncio
import contextlib
import json
import sys

import httpx2
from mcp import Client
from mcp.client.stdio import StdioServerParameters
from mcp.client.streamable_http import streamable_http_client
from jsonschema import Draft202012Validator


async def main():
    config = json.load(open(sys.argv[1]))
    async with contextlib.AsyncExitStack() as stack:
        if config["transport"] == "stdio":
            transport = StdioServerParameters(**config["stdio"])
        else:
            http = await stack.enter_async_context(httpx2.AsyncClient(headers=config["headers"]))
            transport = streamable_http_client(config["url"], http_client=http)
        client = await stack.enter_async_context(Client(transport))
        tools = (await client.list_tools()).tools
        for tool in tools:
            Draft202012Validator.check_schema(tool.input_schema)
            assert tool.output_schema is not None, tool.name
            Draft202012Validator.check_schema(tool.output_schema)
        print(json.dumps({"ready": True, "tools": [t.model_dump(by_alias=True, exclude_none=True) for t in tools]}), flush=True)
        tasks = {}

        async def run(command):
            ident = command["id"]
            async def progress(*args):
                print(json.dumps({"progress": ident, "value": list(args)}), flush=True)
            try:
                result = await client.call_tool(command["name"], command["arguments"], progress_callback=progress)
                data = result.model_dump(by_alias=True, exclude_none=True)
                if not result.is_error:
                    schema = next(t.output_schema for t in tools if t.name == command["name"])
                    Draft202012Validator(schema).validate(result.structured_content)
                print(json.dumps({"id": ident, "result": data}), flush=True)
            except asyncio.CancelledError:
                print(json.dumps({"id": ident, "cancelled": True}), flush=True)
            except Exception as exc:
                print(json.dumps({"id": ident, "error": str(exc)}), flush=True)

        while line := await asyncio.to_thread(sys.stdin.readline):
            command = json.loads(line)
            if command.get("cancel") is not None:
                tasks[command["cancel"]].cancel()
            elif command.get("close"):
                # Close the transport with a call in flight (no cancellation notification).
                break
            else:
                tasks[command["id"]] = asyncio.create_task(run(command))
        for task in tasks.values():
            if not task.done():
                task.cancel()
        await asyncio.gather(*tasks.values(), return_exceptions=True)


asyncio.run(main())
