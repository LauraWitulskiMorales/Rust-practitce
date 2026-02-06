use std::collections::HashSet;

fn held_karp() {

    
}

#[derive(Eq, Hash, PartialEq)]
struct Point {

}

fn dp(subset: HashSet<Point>, endpoint: &Point) {
    // Prüfen, ob Endpunkt Teil des Subsets ist
    // Länge vom subset prüfen
    // wenn Länge = 2 Base Case: return Distanz 0 bis Endpunkt
    // wenn Länge > 2: 
    // bestimme nähesten Punkt (i) vom Endpunkt (j)
    // return dp(subset 2, i) + Distant i zu j
    // 
    
}

fn contains(subset: HashSet<Point>, endpoint: &Point) -> bool {
    subset.contains(endpoint)

}