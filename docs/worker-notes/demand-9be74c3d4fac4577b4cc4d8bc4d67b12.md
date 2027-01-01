Plan: ReplayTest loads 2nd catalog lib via sysprop; maven.yml replay builds it, no $PWD; gate.sh jar step uses target/release lib; new check + selftest.
done: maven.yml relative paths, stage script property check+abs, gate jar step, check_maven_replay.py + selftest. Java steps not run (no built libs).
