# hello-web

A small Rythme web app, deployed on Heroku by RYFORGE.

```sh
rythme run                 # http://localhost:8080
rythme test                # the tests of tests/
```

On Heroku, from a copy of this folder in its own git repository:

```sh
heroku create --buildpack https://github.com/maxlestage/RYFORGE
git push heroku main
```

What matters for Heroku is in `src/main.ry`: the server listens on the port Heroku
gives (`PORT`), on every address (`0.0.0.0`). `.rythme-version` pins the version of
Rythme; without it, the build takes the latest.
