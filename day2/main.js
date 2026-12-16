const pattern = "roygbv";

const path =
  "brrgoooogrovgvrovoobovrrorogbbvbovrvvoobgvobrvorgbvorgbvooorrbbvbboorvrbrbbgoogorvogrgvvobvbovogvrogooobbgoggroorrobrvobvbborbboovobvgvgvobovrrovvgggrorobvrggorgoggrrovobgrborrorggrgvoborrbggvorgvgooobooogbrrgvvvgbovvbgrgobrvvogbrvvoggvgogbogbogvbrvorbvorvoobobvgobvgbvrgorbobrogggrgogovrobbrgrgrgogbgogvovbvboorgbvgbvvbogvrgggvorvoggvbrrrrgbvbgbboobborbovgogvoobgbgrborgooogvvrrbvovobbvgvgvbovovgbrvbggvrogrovvbgbvbgobobbrbrorrbobvbbgorogggoggggovrbbobvvrvvbbrogobgvrvrbrvgvvggoorrbbogbvrrrbbogrggoborgrobvoobbgvbgbgogvvbvbvbvrrvorbrbbbggvgbggggbvobobogrvvbrgrobvvgoggbbvrgbbrogrooobvoogoovbvovbvobovbgoobvogvovborvrvrorgooorbogggoooggogbrvvgovrbbvborovbbvrrbvvgoggrgvoggbrbobgoggorgbgvgggooovooroorobgooggbobogvoooggogorggorgovgovgoboooggbgoggbgogobrggrovgbrovrgvovvvorogoobgovbrvvogbvbrgborooogrbbovgrbborvorgvgbbooogrvgborvbgvvvrrboorggoggrorogbvroggobovvgbgvvbgrvrobovvrggbovvvrobboogovvgbgogvgbbgobbbbgbg";

function getDistance(from, to, cycle = pattern) {
  const n = cycle.length;
  const fromIdx = cycle.indexOf(from);
  const toIdx = cycle.indexOf(to);

  if (fromIdx === -1 || toIdx === -1) {
    throw new RangeError(`character must be in "${cycle}"`);
  }

  return fromIdx === toIdx ? n : (toIdx - fromIdx + n) % n;
}

function main() {
  let totalDistance = 0;
  let current = "r";

  for (const x of path) {
    totalDistance += getDistance(current, x);
    current = x;
  }

  console.log("day 1 answer: ", totalDistance);
}

function mainDayTwo() {
  const arrayPath = [];

  let totalDistance = 0;
  let current = "r";

  for (const x of path) {
    arrayPath.push(x);
  }

  const patternByDistance = ["r", "v", "b", "g", "y", "o"];

  const optimizedPath = [];

  for (const x of patternByDistance) {
    optimizedPath.push(...arrayPath.filter((a) => a === x));
  }

  for (const e of optimizedPath) {
    totalDistance += getDistance(current, e);
    current = e;
  }

  console.log("day 2 answer:", totalDistance);
}

main();

mainDayTwo();
