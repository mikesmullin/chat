---
name: Tested
stages: [test]
labels:
  - {value: tested, score: 1, description: the tests ran and cover the change}
  - {value: partly, score: 0.5, description: the tests ran but do not cover it}
  - {value: untested, score: 0, description: no test ran}
passingScore: 0.8
samplingRate: 50
selfImprovement: true
---
Did the tests run, and do they cover what changed?
