function main() {
  const pattern = "roygbv";
  const path =
    "brrgoooogrovgvrovoobovrrorogbbvbovrvvoobgvobrvorgbvorgbvooorrbbvbboorvrbrbbgoogorvogrgvvobvbovogvrogooobbgoggroorrobrvobvbborbboovobvgvgvobovrrovvgggrorobvrggorgoggrrovobgrborrorggrgvoborrbggvorgvgooobooogbrrgvvvgbovvbgrgobrvvogbrvvoggvgogbogbogvbrvorbvorvoobobvgobvgbvrgorbobrogggrgogovrobbrgrgrgogbgogvovbvboorgbvgbvvbogvrgggvorvoggvbrrrrgbvbgbboobborbovgogvoobgbgrborgooogvvrrbvovobbvgvgvbovovgbrvbggvrogrovvbgbvbgobobbrbrorrbobvbbgorogggoggggovrbbobvvrvvbbrogobgvrvrbrvgvvggoorrbbogbvrrrbbogrggoborgrobvoobbgvbgbgogvvbvbvbvrrvorbrbbbggvgbggggbvobobogrvvbrgrobvvgoggbbvrgbbrogrooobvoogoovbvovbvobovbgoobvogvovborvrvrorgooorbogggoooggogbrvvgovrbbvborovbbvrrbvvgoggrgvoggbrbobgoggorgbgvgggooovooroorobgooggbobogvoooggogorggorgovgovgoboooggbgoggbgogobrggrovgbrovrgvovvvorogoobgovbrvvogbvbrgborooogrbbovgrbborvorgvgbbooogrvgborvbgvvvrrboorggoggrorogbvroggobovvgbgvvbgrvrobovvrggbovvvrobboogovvgbgogvgbbgobbbbgbg";

  const correctedPath = [];

  for (const x of pattern) {
    path.forEach((a) => {
      if (a === x) {
        correctedPath.push(a);
      }
    });
  }

  const distances = {
    r: {
      r: 6,
      o: 1,
      y: 2,
      g: 3,
      b: 4,
      v: 5,
    },
    o: {
      o: 6,
      r: 5,
      y: 1,
      g: 2,
      b: 3,
      v: 4,
    },
    y: {
      y: 6,
      g: 1,
      b: 2,
      v: 3,
      r: 4,
      o: 5,
    },
    g: {
      g: 6,
      b: 1,
      v: 2,
      r: 3,
      o: 4,
      y: 5,
    },
    b: {
      b: 6,
      v: 1,
      r: 2,
      o: 3,
      y: 4,
      g: 5,
    },
    v: {
      v: 6,
      r: 1,
      o: 2,
      y: 3,
      g: 4,
      b: 5,
    },
  };

  let totalDistance = 0;
  let current = "r";

  for (const x of path) {
    totalDistance += distances[current][x];
    current = x;
  }

  console.log(totalDistance);
}

main();
