# Plan: tpt-query on tpt-model (Phase -1, TODO.md)

Status: proposal for review. Nothing in `tpt-query` has changed.
Pins checked: `tpt-model` at `59699b3` (on origin). `tpt-query` at `6b06d02`.

## What the two crates model

| | tpt-query (today) | tpt-model |
|---|---|---|
| Unit of data | `Entity`: id, type, `BTreeMap<String, Value>` fields, parent, children, named edges | A Rust struct that implements `Model`, with a versioned `Schema` |
| Shape | Dynamic. Fields are looked up by name at run time | Static. Each version is its own struct; a derive generates the schema |
| Value types | `Null, Bool, Int(i64), Float(f64), Str, Aabb, List, Map` | `Prim` (`bool, i64, u64, f64, string, bytes, uuid`), `Option`, arrays, named types |
| Relations | `parent`, `children`, named edges via `RelationMap` | Not modelled. Schema has `Named` references only |
| Persistence | None. Change feed (`changes_since`) is optional | `save`/`load` with a versioned envelope, SHA-256 digest, migrations |
| Required traits | none beyond the source trait | `Model`, plus `Serialize`/`DeserializeOwned` for save and load |

The mismatch is the core issue. A query engine runs over records whose shape is known only at
run time. tpt-model describes records whose shape is known at compile time, per version.

## Options

**A. Keep the entity model; use tpt-model for schema and persistence (recommended).**
- tpt-query keeps `Entity`, `Value`, `EntitySource` and the engine. These are tuned for
  determinism and `no_std`, and they are what the query tests check.
- `tpt-query::schema` (field kinds) maps onto tpt-model `TypeDef`/`Field` so a query's field
  declarations can be exported as a tpt-model schema, and a snapshot can be checked with
  `assert_schema_snapshot!`.
- Persistence of entities goes through tpt-model's envelope. Each persisted entity type is a
  `Model` struct in the browser, and `Entity` converts to and from it. That conversion lives in
  the browser (or a small adapter crate), not in tpt-query's core.
- Cost: an adapter, a `serde` dependency for the persistence path (optional feature), and a
  schema mapping table to keep in step with `FieldKind`.

**B. Replace the entity model with generic `Model` types.**
- `EntitySource` becomes generic over `T: Model`, and `Value` goes away.
- This touches every module: `ast`, `dsl`, `engine`, `index`, `spatial`, `live`, `json`,
  `aggregate`, `advisor`, `schema`, and about 10,000 lines of tests and examples.
- Dynamic queries (the DSL and JSON wire format) can't be expressed over a static type without
  a second, dynamic layer. So B keeps the dynamic model anyway.
- Not recommended. It is a rewrite with the same end state as A.

**C. Do nothing and close the item.** The spec's §9 wording says "replace with `tpt-model`".
C needs the spec amended. It would also leave §7.13 (persistence via `Model`) unaddressed.

## Mapping for option A

| tpt-query | tpt-model | Notes |
|---|---|---|
| `FieldKind::Bool` | `Prim::Bool` | exact |
| `FieldKind::Int` | `Prim::I64` | exact |
| `FieldKind::Float` | `Prim::F64` | exact |
| `FieldKind::Str` | `Prim::String` | exact |
| `FieldKind::List` | `TypeRef::Array` | element type not declared in tpt-query; needs a choice |
| `FieldKind::Map` | `TypeDef` struct | keys are dynamic in tpt-query; needs a choice |
| `FieldKind::Aabb` | none | no primitive. Either a named struct of four `F64`, or a new `Prim`. Needs a decision |
| `FieldKind::Any` | none | no equivalent. Dynamic fields cannot be expressed in tpt-model without `Any` |
| `Value::Null` | `TypeRef::Option` | `Null` means "absent" in tpt-query, so `Option` is the closest |
| `EntityId(u64)` | `EntityId` (UUID v7 in tpt-model) | not the same type. Keep `u64` in tpt-query; convert at the boundary |
| `parent`, `children`, named edges | none | stays in tpt-query. tpt-model has no relation type |

## Open questions

1. Option A or B? (Recommendation: A.)
2. `FieldKind::Any` and dynamic maps: is there a use for them in the browser's persisted
   records? If not, the mapping can stay partial.
3. Aabb: named struct, or a new primitive in tpt-model? Changing tpt-model is a sibling-repo
   edit and needs its own decision.
4. Should the spec's §9 wording change from "replace with tpt-model" to "adopt tpt-model for
   schema and persistence"? Option A needs that change, or the Phase -1 item stays open.
5. Persistence format: JSON (`json` feature) or tpt-model's envelope? They don't share a
   format, and the envelope gives schema evolution.

## Next steps (after the decision)

1. Write the mapping as a table in `tpt-query/docs/` and check it against `schema.rs`.
2. Add `tpt-model` as an optional dependency behind a `model` feature, pinned by revision.
3. Add the schema export and one round-trip test for each `FieldKind`.
4. Write the browser's persistence adapter after §7.13 is scheduled.
