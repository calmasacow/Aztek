// MFnExpression: creation, the expression text, the default object, animation, evaluation and unit conversion.

#include <maya/MDoubleArray.h>
#include <maya/MFnExpression.h>
#include <maya/MObject.h>

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <string>

#define CHECK(expression) do { if (!(expression)) { std::fprintf(stderr, "%s\n", #expression); std::abort(); } } while (false)

int main() {
    CHECK(std::string(MFnExpression::className()) == "MFnExpression");
    MFnExpression empty;
    CHECK(empty.type() == MFn::kExpression);
    MStatus status = MS::kFailure;
    CHECK(empty.expression(&status).length() == 0);
    CHECK(status == MS::kFailure);

    MFnExpression maker;
    MObject object = maker.create("1 + 2 * 3", MObject::kNullObj, &status);
    CHECK(status == MS::kSuccess && !object.isNull());
    CHECK(object.apiType() == MFn::kExpression);

    MFnExpression expression(object, &status);
    CHECK(status == MS::kSuccess);
    CHECK(std::string(expression.expression(&status).asChar()) == "1 + 2 * 3");
    CHECK(status == MS::kSuccess);

    MDoubleArray result;
    CHECK(expression.evaluate(result) == MS::kSuccess);
    CHECK(result.length() == 1 && std::fabs(result[0] - 7.0) < 1.0e-9);

    CHECK(expression.setExpression("(2 + 3) * 4; -6 / 2") == MS::kSuccess);
    CHECK(expression.evaluate(result) == MS::kSuccess);
    CHECK(result.length() == 2 && std::fabs(result[0] - 20.0) < 1.0e-9 && std::fabs(result[1] + 3.0) < 1.0e-9);
    MString text;
    CHECK(expression.getExpression(text) == MS::kSuccess);
    CHECK(std::string(text.asChar()) == "(2 + 3) * 4; -6 / 2");

    CHECK(expression.setExpression("not an expression") == MS::kSuccess);
    CHECK(expression.evaluate(result) == MS::kFailure);
    CHECK(expression.setExpression("") == MS::kSuccess);
    CHECK(expression.evaluate(result) == MS::kFailure);

    CHECK(!expression.isAnimated(&status) && status == MS::kSuccess);
    CHECK(expression.setAnimated(true) == MS::kSuccess);
    CHECK(expression.isAnimated(&status) && status == MS::kSuccess);
    CHECK(expression.setAnimated(false) == MS::kSuccess);
    CHECK(!expression.isAnimated());

    CHECK(expression.unitConversion(&status) == MFnExpression::kAll);
    CHECK(expression.setUnitConversion(MFnExpression::kAngularOnly) == MS::kSuccess);
    CHECK(expression.unitConversion(&status) == MFnExpression::kAngularOnly);
    CHECK(expression.setUnitConversion(static_cast<MFnExpression::UnitConversion>(99)) == MS::kInvalidParameter);

    MObject defaultObject;
    CHECK(expression.getDefaultObject(defaultObject) == MS::kSuccess);
    CHECK(defaultObject.isNull());
    CHECK(expression.setDefaultObject(object) == MS::kSuccess);
    CHECK(expression.getDefaultObject(defaultObject) == MS::kSuccess);
    CHECK(defaultObject == object);

    const MObject constObject = object;
    MFnExpression constExpression(constObject, &status);
    CHECK(status == MS::kSuccess);
    CHECK(constExpression.unitConversion(&status) == MFnExpression::kAngularOnly);
    return 0;
}
