# Yaguara

Yaguara is an abstraction for building TT-RPG systems. It contains a domain-specific language (DSL) implemented in Rust, designed for declarative specification of entities, their states, resources, and their transformations.

## Features

- Custom DSL grammar implemented using Pest parser
- Support for:
  - Attribute declarations (e.g., Strength, Dexterity, Health)
  - Resource definitions (e.g., Hit Points, Mana, Action Points)
  - Effect specifications with parameters (e.g., Damage, Healing, Buff/Debuff)
  - Conditional clauses using `where` statements
  - Type expressions
  - Binding declarations

## Installation

Ensure you have Rust and Cargo installed, then:

```bash
git clone [your-repository-url]
cd yaguara
cargo build
```

## Usage

The Yaguara language supports the following syntax:

```yaguara
// Attribute declarations for character stats
attribute strength number
attribute dexterity number
attribute health number

// Resource declarations for game mechanics
resource hit_points number
resource action_points number

// Effect declaration for a basic attack
effect basic_attack[attacker: entity, target: entity, weapon_damage: number] where
    affects target@hit_points = target@hit_points - weapon_damage

// Effect for a healing spell
effect heal_spell[caster: entity, target: entity, healing_power: number] where
    affects target@hit_points = min(
        target@hit_points + healing_power,
        target@health * 10
    )
```

## Example RPG System

Here's how you might define a simple combat system:

```yaguara
// Basic character attributes
attribute strength number
attribute dexterity number
attribute constitution number

// Derived attributes
attribute max_health number
attribute armor_class number

// Resources
resource current_hp number
resource initiative number

// Combat effects
effect roll_initiative[character: entity] where
    affects character@initiative = d20() + character@dexterity

effect attack[attacker: entity, target: entity] where
    affects target@current_hp = target@current_hp - max(
        attacker@strength + d8(),
        0
    )
```

## Dependencies

- [pest](https://crates.io/crates/pest) (2.6) - Parser generator
- [pest_derive](https://crates.io/crates/pest_derive) (2.6) - Pest parser derivation
- [indoc](https://crates.io/crates/indoc) (2) - Indented document literals

## Development

To run tests:

```bash
cargo test
```

## License

[Your chosen license]
