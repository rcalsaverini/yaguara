data Tag tag = Tag

class (Stacker tag a) where
    stack :: Tag tag -> a -> a -> a

class (Validate tag a) where
    validate :: Tag tag -> a -> a -> a

class (Stacker tag a, Validate tag a) => (Attribute tag a) where
    