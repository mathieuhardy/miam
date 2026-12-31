# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.2](https://github.com/mathieuhardy/miam/compare/v0.0.1...v0.0.2) - 2026-12-31

### Added

- *(audit)* add AuditEvent struct
- *(core)* add IdRepr trait
- add tenant models in miam-core
- *(audit)* add CorrelationId
- *(testing)* add miam-testkit
- *(core)* add IdGenerator trait
- *(core)* add attribute module
- *(core)* add ActorChain structure
- *(core)* add SubjectRef struct
- *(core)* add store structures
- *(core)* add versioning structures
- *(core)* add clock trait and structs
- *(core)* add Action and ResourceType traits
- *(core)* add Action and ResourceType to IdFamily
- *(core)* add StringsIds struct
- *(core)* add IdFamily trait
- *(core)* add SubjectId type
- *(core)* add IdCodec trait
- *(testing)* add CounterIds struct

### Documentation

- migrate to no Claude MIT license

### Other

- *(miam-audit)* fix typos
- *(miam-core)* fix typos

### Tests

- *(core)* rework id tests

## [0.0.1](https://github.com/mathieuhardy/miam/releases/tag/v0.0.1) - 2026-12-23

### Added

- add façade crate
