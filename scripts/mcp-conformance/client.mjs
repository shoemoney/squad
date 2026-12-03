// Official TypeScript SDK, using its published JavaScript entrypoints.
import fs from 'node:fs';
import readline from 'node:readline';
import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { StdioClientTransport } from '@modelcontextprotocol/sdk/client/stdio.js';
import { StreamableHTTPClientTransport } from '@modelcontextprotocol/sdk/client/streamableHttp.js';
import Ajv from 'ajv/dist/2020.js';
import addFormats from 'ajv-formats';

const config = JSON.parse(fs.readFileSync(process.argv[2], 'utf8'));
const client = new Client({ name: 'offline-conformance', version: '1' });
const transport = config.transport === 'stdio'
  ? new StdioClientTransport(config.stdio)
  : new StreamableHTTPClientTransport(new URL(config.url), { requestInit: { headers: config.headers } });
const emit = value => process.stdout.write(JSON.stringify(value) + '\n');
await client.connect(transport);
const { tools } = await client.listTools();
const ajv = new Ajv({ strict: false });
addFormats(ajv);
for (const tool of tools) {
  ajv.compile(tool.inputSchema);
  if (!tool.outputSchema) throw Error(`Missing output schema: ${tool.name}`);
  ajv.compile(tool.outputSchema);
}
emit({ ready: true, tools });
const controllers = new Map();
const running = new Set();
async function run(command) {
  const controller = new AbortController();
  controllers.set(command.id, controller);
  try {
    const result = await client.callTool({ name: command.name, arguments: command.arguments }, undefined, {
      signal: controller.signal, timeout: 30000,
      onprogress: value => emit({ progress: command.id, value }),
    });
    const schema = tools.find(t => t.name === command.name)?.outputSchema;
    if (!result.isError && schema && !ajv.validate(schema, result.structuredContent)) throw Error(ajv.errorsText());
    emit({ id: command.id, result });
  } catch (error) {
    emit({ id: command.id, error: String(error), cancelled: controller.signal.aborted });
  }
}
for await (const line of readline.createInterface({ input: process.stdin })) {
  const command = JSON.parse(line);
  if (command.cancel !== undefined) controllers.get(command.cancel).abort();
  else if (command.close) break;
  else {
    const task = run(command);
    running.add(task);
    task.finally(() => running.delete(task));
  }
}
if (config.transport === 'http') await transport.terminateSession();
await client.close();
await Promise.allSettled(running);
