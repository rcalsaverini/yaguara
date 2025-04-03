use indoc::indoc;
use yaguara::parser::parse_yaguara;

const program: &str = indoc! {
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
fn test_parsing() {
    parse_yaguara(program).unwrap();
}
