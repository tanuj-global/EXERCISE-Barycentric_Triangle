# Rotating animation of barycentric interpolation over a triangle

**Based on:** Terminal is All You Need by Tsoding [video](https://www.youtube.com/watch?v=hKXsGZGeOic) [git](https://gist.github.com/rexim/fa2ee7351a519d4dfbcc414bde4f2400)

## Build & Run
```
// Build
$ rustc src/main.rs
// Run
$ ./main.rs
```

**To Do:**
  - [ ] Replace ^2 interpolation with okLAB
  - [ ] Clarify the language in the explanation text and associated maths
  - [ ] add line level code explainers
  - [ ] Allow passing Base, Height, and Scale as CMD arguments
  - [ ] factor out drawing from rendering
  - [ ] add a second rendering system for Wayland (or Vulkan)

---

## Deriving the Barycentric Coordinate for the color Interpolation
 A triangle with `(3)` vertices `(v1,v2,v3)` each has a color associated with it `(v1_c,v2_c,v3_c)`. Any position `(p)` within that triangle is going to be a mixture of those colors. The proportion with which those colors are mixed are based on the distance of `(p)` from `(v1,v2,v3)`. This distance of `(p)` from `(v1,v2,v3)` can be called `(u1,u2,u3)`.

```
p = u1*v1 + u2*v2 + u3*v3
```

To get `(p_c)` multiply the distance of `(p)` from each of the vertices with the color at each of those vertices.
```
p_c = u1*v1_c + u2*v2_c + u3*v3_c
```

Each vertex is effectively a vector so we can expand it into separate equations for `(x)` and `(y)`.
```
┌ x1*u1 + x2*u2 + x3*u3 = x
└ y1*u1 + y2*u2 + y3*u3 = y
```

A property of trilinear interpolations is when `(p)` in within the boundaries of `(v1,v2,v3)` then the sum of all the distance to the vertices add to `1`.
```
u1 + u2 + u3 = 1
``` 

This results in a system of equation with `(3)` unknowns.
```
╭ u1 + u2 + u3 = 1
| x1*u1 + x2*u2 + x3*u3 = x
╰ y1*u1 + y2*u2 + y3*u3 = y
```

### Solve for `(u1,u2,u3)`

Algebraically reduce the system of equations down to `(2)` unknowns by defining `(u3)` in terms of `(u1,u2)`
```
u1 + u2 + u3 = 1
u3 = 1 - u1 - u2
```

Substitute `(u3)` into the other equations
```
┌ x1*u1 + x2*u2 + x3*(1 - u1 - u2) = x
└ y1*u1 + y2*u2 + y3*(1 - u1 - u2) = y
```

Simplify this down
```
┌ x1*u1 + x2*u2 + x3 - x3*u1 - x3*u2 = x
└ y1*u1 + y2*u2 + y3 - y3*u1 - y3*u2 = y

┌ x1*u1 - x3*u1 + x2*u2 - x3*u2 + x3 = x
└ y1*u1 - y3*u1 + y2*u2 - y3*u2 + y3 = y

┌ x1*u1 - x3*u1 + x2*u2 - x3*u2 = x - x3
└ y1*u1 - y3*u1 + y2*u2 - y3*u2 = y - y3

┌ u1(x1 - x3) + u2(x2 - x3) = (x - x3)
└ u1(y1 - y3) + u2(y2 - y3) = (y - y3)
```

These two equations can be represented by a set of matrices `(A,U,B)` such that multipling them gives back the original equations
```
A * U = B

A = ┌ (x1 - x3) (x2 - x3) ┐
    └ (y1 - y3) (y2 - y3) ┘

U = ┌ u1 ┐
    └ u2 ┘
    
B = ┌ (x - x3) ┐
    └ (y - y3) ┘
```

Solve for `(U)` by multiply the inverse of `(A)` with `(B)`
```
U = A^{-1} * B
```

Calculate the inverse of `(A)` by dividing the adjoint of `(A)` with the determinant of `(A)`
```
A^{-1} = adj_a / det_a

adjA = ┌ (y2 - y3) -(x2 - x3) ┐
       └ -(y1 - y3) (x1 - x3) ┘

detA = (x1 - x3)*(y2 - y3) - (x2 - x3)*(y1 - y3)

A^{-1} = ┌ (y2 - y3)/det_a -(x2 - x3)/det_a ┐
         └ -(y1 - y3)/det_a (x1 - x3)/det_a ┘
```
Substitute A^{-1} in the formula
```
U = ┌ (y2 - y3)*(x - x3)/det_a - (x2 - x3)*(y - y3)/det_a ┐
    └ (x1 - x3)*(y - y3)/det_a - (y1 - y3)*(x - x3)/det_a ┘ 

u1 = (y2 - y3)*(x - x3)/det_a - (x2 - x3)*(y - y3)/det_a
u2 = (x1 - x3)*(y - y3)/det_a - (y1 - y3)*(x - x3)/det_a

u1 = ((y2 - y3)*(x - x3) - (x2 - x3)*(y - y3)) * (1 / det_a)
u2 = ((x1 - x3)*(y - y3) - (y1 - y3)*(x - x3)) * (1 / det_a)
```

This is the set of equations that need to be implemented to get the values of `(u1, u2, u3)`
```
detA = (x1 - x3)*(y2 - y3) - (x2 - x3)*(y1 - y3)
u1 = ((y2 - y3)*(x - x3) - (x2 - x3)*(y - y3)) * (1 / det_a)
u2 = ((x1 - x3)*(y - y3) - (y1 - y3)*(x - x3)) * (1 / det_a)
u3 = 1 - u1 - u2
```