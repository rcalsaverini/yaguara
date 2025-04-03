use indoc::indoc;
use yaguara::parser::{ parse_yaguara, parse_expression };
use yaguara::dsl::Expr;

const PROGRAM: &str = indoc! {
    "
    attribute STR Int
    attribute CON Int
    
    resource HitPoints Int
    resource Concentration Maybe(Action)

    effect TakeDamage[damageAmount: Int] where
        affects hp@HitPoints = hp - damageAmount
        affects conc@Concentration = (roll > difficulty) where
            roll = d20.roll + self.CON
            difficulty = max(damageAmount / 2, 10)
    "
};

#[test]
fn test_parse_expression() {
    let output = parse_expression("attribute STR Int").unwrap();
    assert_eq!(output, Expr::Attribute("STR".to_string(), "Int".to_string()));
}

#[test]
fn test_parsing() {
    parse_yaguara(PROGRAM).unwrap();
}
