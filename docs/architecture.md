# ADR-001: MVP architecture and service boundaries

Status: Proposed · 27 December 2026

## Context

We are building a small version control system, mainly to learn. The MVP tracks a code directory locally, pushes snapshots to a server and shows the uploaded files on a web page.

The design must be simple enough for one developer, never lose committed data, and leave room to scale later. It assumes one user, one branch (`main`), fast-forward pushes only, and no `clone`, `pull` or merge.

## Decision

Build a **command line client** and a **modular monolith server**: one deployable service with strict internal modules. Objects go in object storage and refs go in a relational database.

```
CLI ──────┐
          ├── HTTPS ──> API server ──┬──> Object storage (blobs, trees, commits)
Web page ─┘                          └──> Database (repositories, refs, tokens)
```

## Boundaries and responsibilities

| Component | Owns | Must not |
| --- | --- | --- |
| CLI | Arguments and output | Contain version control rules |
| Core library | Object formats, hashing, commit history rules | Know about HTTP or the database |
| Local repository | Working directory, index, local objects and refs | Depend on the server to commit |
| Transport (client) | Push protocol and retries | Change local history |
| API module | Authentication, validation, request handling | Access storage directly |
| Push module | Object verification, completeness, ref updates | Render pages |
| Browse module | Reading `main`, its commit and its trees | Write anything |
| Object store adapter | Saving and fetching objects by ID | Interpret their contents |
| Metadata adapter | Repositories, refs, token hashes | Store file contents |
| Web page | Displaying files | Access storage or the database |

Dependencies point inward: the CLI and server use the core library, and the core library depends on neither. Storage is reached only through `ObjectStore` and `RefStore` interfaces.

## Server contract

| Request | Purpose |
| --- | --- |
| `GET /repos/{repo}/refs/main` | Read the current commit ID |
| `POST /repos/{repo}/objects/missing` | Given candidate IDs, return those not stored |
| `PUT /repos/{repo}/objects/{id}` | Upload one object; safe to repeat |
| `POST /repos/{repo}/refs/main` | Move `main` from an expected old ID to a new ID |
| `GET /repos/{repo}/files` | List the files at `main` |

## Rules that must always hold

1. Objects are immutable, and the ID is the SHA-256 of the object’s type, length and content.
2. The server recomputes every ID before accepting an object.
3. `main` moves only when every object reachable from the new commit exists.
4. The new commit must descend from the old one, except on the first push.
5. The ref update is a compare-and-swap in one database transaction.
6. Paths that could escape the repository are rejected.
7. Every write request requires a token over HTTPS. Reads do too unless the repository is deliberately public.

## Alternatives considered

| Option | Why not now |
| --- | --- |
| Microservices | Adds deployment and failure handling before there is load to justify it |
| Objects in the database | Simple at first, but large files make backups and growth harder |
| Everything on the server’s disk | Fine for development, but harder to run several servers |
| Full Git compatibility | Constrains the design and distracts from learning the basics |

## Consequences

**Benefits:** local work needs no network, a failed push leaves `main` intact, and storage can be swapped behind its interface.

**Costs:** there are two data stores to back up, failed pushes can leave unused objects, and uploading one object per request will be slow for large repositories.

## Revisit when

- Upload time becomes a problem: batch or pack objects.
- A second user appears: add permissions.
- Branches, `pull` or merge are needed: extend the ref and history rules.
- One module needs to scale on its own: consider splitting it out.

## Open questions

- How does the client choose which IDs to ask about, without checking every object on each push?
- What exact byte format do trees and commits use?
- Which implementation language will you use?
