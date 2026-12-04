# Stable MCP/data inventory IDs

The historical summary keeps its original cited IDs. The later source-contract rows use the following distinct IDs. Their evidence dependencies point to the original case IDs; historical result files and policy citations are unchanged.

| Original ID retained | Later source-contract ID |
| --- | --- |
| `data-migration-01` | `data-migration-01-contract` |
| `data-migration-02` | `data-migration-02-contract` |
| `data-migration-03` | `data-migration-03-contract` |
| `data-migration-04` | `data-migration-04-contract` |
| `data-migration-05` | `data-migration-05-contract` |
| `data-migration-06` | `data-migration-06-contract` |
| `data-migration-07` | `data-migration-07-contract` |
| `data-migration-08` | `data-migration-08-contract` |
| `data-migration-09` | `data-migration-09-contract` |
| `data-migration-10` | `data-migration-10-contract` |
| `data-migration-11` | `data-migration-11-contract` |
| `data-migration-12` | `data-migration-12-contract` |
| `data-migration-13` | `data-migration-13-contract` |
| `data-migration-14` | `data-migration-14-contract` |
| `data-migration-15` | `data-migration-15-contract` |
| `data-migration-16` | `data-migration-16-contract` |
| `data-migration-17` | `data-migration-17-contract` |
| `data-migration-18` | `data-migration-18-contract` |
| `data-migration-19` | `data-migration-19-contract` |
| `data-older-binary-newer-schema` | `data-older-binary-newer-schema-contract` |
| `data-session-rename` | `data-session-rename-contract` |
| `data-session-delete` | `data-session-delete-contract` |
| `data-session-delete-directory-refusal` | `data-session-delete-directory-refusal-contract` |
| `data-session-delete-database-refusal` | `data-session-delete-database-refusal-contract` |
| `data-session-delete-hardlink-refusal` | `data-session-delete-hardlink-refusal-contract` |
| `data-session-delete-receipt-exclusive` | `data-session-delete-receipt-exclusive-contract` |
| `data-session-delete-confirmation-clean` | `data-session-delete-confirmation-clean-contract` |

Regenerate with `python3 scripts/e2e/inventory_mcp_data.py --write`. The generator and result collector validate all quoted and unquoted IDs before filtering. The existing Rust inventory mutation gate also exercises duplicate-ID refusals.
