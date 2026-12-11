package rules

import (
	"testing"

	"github.com/stretchr/testify/assert"
	must "github.com/stretchr/testify/require"
	"github.com/stretchr/testify/suite"
)

func TestAdd(t *testing.T) {
	assert.True(t, true)
	must.Equal(t, 2, 1+1)
	assert.Equalf(t, 3, 3, "adds")
	assert.Equal(t, 3, Add(1, 2))
	assert.Fail(t, "unreachable")
}

func adds(check *assert.Assertions) {
	check.Equal(3, 3)
}

func TestAddWithNew(t *testing.T) {
	is := assert.New(t)
	is.True(Add(1, 2) == 3, "adds")
	is.True(true, "adds")
}

func TestAddWithBoth(t *testing.T) {
	is, has := assert.New(t), must.New(t)
	is.Equal(3, Add(1, 2))
	has.Equal(3, 3)
}

func TestAddWithVar(t *testing.T) {
	var is = assert.New(t)
	var has *must.Assertions = must.New(t)
	is.True(true)
	has.Equal(3, 3)
	assert.New(t).True(true)
	newCheck(t).True(true)
}

func newCheck(t *testing.T) *assert.Assertions {
	return assert.New(t)
}

type AddSuite struct {
	suite.Suite
	check *assert.Assertions
}

func (s *AddSuite) TestAdd() {
	s.True(true)
	s.Equal(3, Add(1, 2))
	s.Require().Equal(3, 3)
	s.check.NoError(nil)
}

type quietSuite struct {
	*AddSuite
}

func (q quietSuite) True(value bool) {}

func (q quietSuite) TestAdd() {
	q.True(true)
	q.Equal(3, 3)
}
