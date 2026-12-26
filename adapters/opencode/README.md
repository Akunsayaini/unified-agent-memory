# OpenCode integration

The V1 and V2 configuration examples are in this directory. For pinned OpenCode v2.6.7, file-based discovery did not return a server in the isolated CI environment; the documented runtime registration API successfully connected to UAM. Use the runtime registration helper if discovery does not work.

1. Initialize the private UAM database with the correct scope.
2. Start the trusted local OpenCode server using its own documentation.
3. Set OPENCODE_PASSWORD in the helper process if the server uses authentication.
4. Run:

```sh
python adapters/opencode/register.py --server http://127.0.0.1:4096 --directory /absolute/project --binary /absolute/uam --db /absolute/memory.db --scope project
```

Replace the server address with the actual listening address. The helper rejects remote hosts and redirects, does not send credentials to UAM, and uses read-only mode by default. Registration is runtime-only and must be repeated after server restart. File-based discovery and end-to-end model task success remain separate verification gates.
